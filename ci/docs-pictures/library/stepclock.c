/*
 * stepclock: an LD_PRELOAD library that makes a game render at exactly STEP_FPS frames a second of
 * its own time, however slow the machine draws them, and hands every frame to a pipe.
 *
 * The game's clocks (clock_gettime, gettimeofday, time) stand still within a frame and move on by
 * 1/STEP_FPS at each buffer swap. Timed waits are translated back to real time. When STEP_OUT is
 * set, each swapped frame is read back (RGBA, bottom up) and written there while capturing:
 * capture is on while the file STEP_ON exists, or from STEP_FROM to STEP_TO seconds of game time.
 * A log at STEP_LOG records the game time of every captured frame and of the sound device's start
 * (its opening, and the first context, when OpenAL Soft's wave writer starts).
 * With STEP_SLEEP=1 a sleep of the main thread moves the game's clock on by as long, for games that
 * wait for their clock to tick while they load. STEP_MAX_FRAMES ends the game after that many.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <semaphore.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

typedef unsigned int GLenum;
typedef int GLint;
typedef int GLsizei;
typedef void GLvoid;

#define GL_RGBA 0x1908
#define GL_UNSIGNED_BYTE 0x1401
#define GL_PACK_ALIGNMENT 0x0D05
#define GL_PACK_ROW_LENGTH 0x0D02
#define GL_PACK_SKIP_ROWS 0x0D03
#define GL_PACK_SKIP_PIXELS 0x0D04
#define GL_READ_BUFFER 0x0C02
#define GL_BACK 0x0405
#define GL_READ_FRAMEBUFFER 0x8CA8
#define GL_READ_FRAMEBUFFER_BINDING 0x8CAA
#define GL_PIXEL_PACK_BUFFER 0x88EB
#define GL_PIXEL_PACK_BUFFER_BINDING 0x88ED
#define GL_VIEWPORT 0x0BA2

static int (*real_clock_gettime)(clockid_t, struct timespec *);
static int (*real_cond_timedwait)(pthread_cond_t *, pthread_mutex_t *, const struct timespec *);
static int (*real_cond_clockwait)(pthread_cond_t *, pthread_mutex_t *, clockid_t, const struct timespec *);
static int (*real_sem_timedwait)(sem_t *, const struct timespec *);
static int (*real_clock_nanosleep)(clockid_t, int, const struct timespec *, struct timespec *);
static int (*real_nanosleep)(const struct timespec *, struct timespec *);
static int (*real_usleep)(useconds_t);
static int sleep_moves;
static pthread_t main_thread;

static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static int ready;
static double fps = 60.0;
static int64_t grace_ns = 5000000000LL;
static int64_t base_mono, base_real;
static int64_t vt_swap;
static int64_t real_at_swap;
static int64_t vt_floor;
static uint64_t frame_no;
static int out_fd = -1;
static const char *on_file;
static double cap_from = -1, cap_to = -1;
static uint64_t max_frames;
static FILE *log_f;
static int width, height;
static unsigned char *pixels;

static int64_t ts_ns(const struct timespec *t) { return (int64_t)t->tv_sec * 1000000000LL + t->tv_nsec; }
static struct timespec ns_ts(int64_t n)
{
    struct timespec t = {n / 1000000000LL, n % 1000000000LL};
    if (t.tv_nsec < 0) { t.tv_nsec += 1000000000LL; t.tv_sec -= 1; }
    return t;
}

static int64_t raw_now(clockid_t c)
{
    struct timespec t;
    real_clock_gettime(c, &t);
    return ts_ns(&t);
}

__attribute__((constructor)) static void init(void)
{
    if (ready) return;
    real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
    real_cond_timedwait = dlvsym(RTLD_NEXT, "pthread_cond_timedwait", "GLIBC_2.3.2");
    if (!real_cond_timedwait) real_cond_timedwait = dlsym(RTLD_NEXT, "pthread_cond_timedwait");
    real_cond_clockwait = dlsym(RTLD_NEXT, "pthread_cond_clockwait");
    real_sem_timedwait = dlsym(RTLD_NEXT, "sem_timedwait");
    real_clock_nanosleep = dlsym(RTLD_NEXT, "clock_nanosleep");
    real_nanosleep = dlsym(RTLD_NEXT, "nanosleep");
    real_usleep = dlsym(RTLD_NEXT, "usleep");
    main_thread = pthread_self();
    const char *e;
    if ((e = getenv("STEP_FPS"))) fps = atof(e);
    if ((e = getenv("STEP_GRACE"))) grace_ns = (int64_t)(atof(e) * 1e9);
    if ((e = getenv("STEP_SLEEP"))) sleep_moves = atoi(e);
    if ((e = getenv("STEP_MAX_FRAMES"))) max_frames = strtoull(e, NULL, 10);
    if ((e = getenv("STEP_FROM"))) cap_from = atof(e);
    if ((e = getenv("STEP_TO"))) cap_to = atof(e);
    on_file = getenv("STEP_ON");
    if ((e = getenv("STEP_LOG"))) log_f = fopen(e, "a");
    base_mono = raw_now(CLOCK_MONOTONIC);
    base_real = raw_now(CLOCK_REALTIME);
    real_at_swap = base_mono;
    ready = 1;
}

/* Nanoseconds of game time since the start. */
static int64_t vnow(void)
{
    pthread_mutex_lock(&lock);
    int64_t since = raw_now(CLOCK_MONOTONIC) - real_at_swap;
    int64_t v = vt_swap + (since > grace_ns ? since - grace_ns : 0);
    if (v < vt_floor) v = vt_floor;
    vt_floor = v;
    pthread_mutex_unlock(&lock);
    return v;
}

static int virtual_clock(clockid_t c)
{
    return c == CLOCK_MONOTONIC || c == CLOCK_MONOTONIC_RAW || c == CLOCK_MONOTONIC_COARSE ||
           c == CLOCK_BOOTTIME || c == CLOCK_REALTIME || c == CLOCK_REALTIME_COARSE;
}

static int is_real(clockid_t c) { return c == CLOCK_REALTIME || c == CLOCK_REALTIME_COARSE; }

int clock_gettime(clockid_t c, struct timespec *t)
{
    init();
    if (!virtual_clock(c)) return real_clock_gettime(c, t);
    *t = ns_ts((is_real(c) ? base_real : base_mono) + vnow());
    return 0;
}

int gettimeofday(struct timeval *restrict tv, void *restrict tz)
{
    (void)tz;
    init();
    if (tv != NULL) {
        int64_t n = base_real + vnow();
        tv->tv_sec = n / 1000000000LL;
        tv->tv_usec = (n % 1000000000LL) / 1000;
    }
    return 0;
}

time_t time(time_t *out)
{
    init();
    time_t s = (time_t)((base_real + vnow()) / 1000000000LL);
    if (out) *out = s;
    return s;
}

/* An absolute deadline in game time, as an absolute deadline on the real clock c. */
static struct timespec to_real(clockid_t c, const struct timespec *abs)
{
    int64_t a = ts_ns(abs);
    int64_t vn = (is_real(c) ? base_real : base_mono) + vnow();
    int64_t left = a - vn;
    if (left < 0) left = 0;
    return ns_ts(raw_now(c) + left);
}

/* A deadline far below the wall clock was made from a monotonic clock. */
static clockid_t guess_clock(const struct timespec *abs)
{
    return abs->tv_sec < base_real / 1000000000LL / 2 ? CLOCK_MONOTONIC : CLOCK_REALTIME;
}

int pthread_cond_timedwait(pthread_cond_t *restrict cv, pthread_mutex_t *restrict m, const struct timespec *restrict abs)
{
    init();
    struct timespec r = to_real(guess_clock(abs), abs);
    return real_cond_timedwait(cv, m, &r);
}

int pthread_cond_clockwait(pthread_cond_t *restrict cv, pthread_mutex_t *restrict m, clockid_t c, const struct timespec *restrict abs)
{
    init();
    struct timespec r = virtual_clock(c) ? to_real(c, abs) : *abs;
    return real_cond_clockwait(cv, m, c, &r);
}

int sem_timedwait(sem_t *restrict s, const struct timespec *restrict abs)
{
    init();
    struct timespec r = to_real(CLOCK_REALTIME, abs);
    return real_sem_timedwait(s, &r);
}

static void slept(const struct timespec *d)
{
    if (!sleep_moves || !pthread_equal(pthread_self(), main_thread)) return;
    int64_t n = ts_ns(d);
    if (n <= 0) return;
    int64_t v = vnow();
    pthread_mutex_lock(&lock);
    if (vt_floor < v + n) vt_floor = v + n;
    pthread_mutex_unlock(&lock);
}

int clock_nanosleep(clockid_t c, int flags, const struct timespec *req, struct timespec *rem)
{
    init();
    if ((flags & TIMER_ABSTIME) && virtual_clock(c)) {
        struct timespec r = to_real(c, req);
        return real_clock_nanosleep(c, flags, &r, rem);
    }
    slept(req);
    return real_clock_nanosleep(c, flags, req, rem);
}

int nanosleep(const struct timespec *req, struct timespec *rem)
{
    init();
    slept(req);
    return real_nanosleep(req, rem);
}

int usleep(useconds_t us)
{
    init();
    struct timespec d = ns_ts((int64_t)us * 1000);
    slept(&d);
    return real_usleep(us);
}

static void *gl(const char *name)
{
    static void *(*gpa)(const char *);
    void *p = dlsym(RTLD_DEFAULT, name);
    if (p) return p;
    if (!gpa) gpa = dlsym(RTLD_DEFAULT, "glXGetProcAddressARB");
    if (!gpa) {
        void *h = dlopen("libGL.so.1", RTLD_NOW | RTLD_NOLOAD);
        if (h) gpa = dlsym(h, "glXGetProcAddressARB");
    }
    return gpa ? gpa(name) : NULL;
}

static int capturing(double t)
{
    if (out_fd < 0) return 0;
    if (on_file) {
        struct stat st;
        return stat(on_file, &st) == 0;
    }
    if (cap_from >= 0 && t < cap_from) return 0;
    if (cap_to >= 0 && t >= cap_to) return 0;
    return 1;
}

static void grab(void)
{
    static void (*ReadPixels)(GLint, GLint, GLsizei, GLsizei, GLenum, GLenum, GLvoid *);
    static void (*GetIntegerv)(GLenum, GLint *);
    static void (*PixelStorei)(GLenum, GLint);
    static void (*ReadBuffer)(GLenum);
    static void (*BindFramebuffer)(GLenum, unsigned);
    static void (*BindBuffer)(GLenum, unsigned);
    static void (*Finish)(void);
    if (!ReadPixels) {
        ReadPixels = gl("glReadPixels");
        GetIntegerv = gl("glGetIntegerv");
        PixelStorei = gl("glPixelStorei");
        ReadBuffer = gl("glReadBuffer");
        BindFramebuffer = gl("glBindFramebuffer");
        BindBuffer = gl("glBindBuffer");
        Finish = gl("glFinish");
    }
    if (!ReadPixels || !GetIntegerv) return;
    GLint fb = 0, rb = 0, pbo = 0, al = 4, rl = 0, sr = 0, sp = 0;
    if (BindFramebuffer) GetIntegerv(GL_READ_FRAMEBUFFER_BINDING, &fb);
    if (BindBuffer) GetIntegerv(GL_PIXEL_PACK_BUFFER_BINDING, &pbo);
    GetIntegerv(GL_READ_BUFFER, &rb);
    GetIntegerv(GL_PACK_ALIGNMENT, &al);
    GetIntegerv(GL_PACK_ROW_LENGTH, &rl);
    GetIntegerv(GL_PACK_SKIP_ROWS, &sr);
    GetIntegerv(GL_PACK_SKIP_PIXELS, &sp);
    if (BindFramebuffer) BindFramebuffer(GL_READ_FRAMEBUFFER, 0);
    if (BindBuffer) BindBuffer(GL_PIXEL_PACK_BUFFER, 0);
    if (ReadBuffer) ReadBuffer(GL_BACK);
    PixelStorei(GL_PACK_ALIGNMENT, 1);
    PixelStorei(GL_PACK_ROW_LENGTH, 0);
    PixelStorei(GL_PACK_SKIP_ROWS, 0);
    PixelStorei(GL_PACK_SKIP_PIXELS, 0);
    if (Finish) Finish();
    ReadPixels(0, 0, width, height, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
    PixelStorei(GL_PACK_ALIGNMENT, al);
    PixelStorei(GL_PACK_ROW_LENGTH, rl);
    PixelStorei(GL_PACK_SKIP_ROWS, sr);
    PixelStorei(GL_PACK_SKIP_PIXELS, sp);
    if (ReadBuffer) ReadBuffer(rb);
    if (BindBuffer) BindBuffer(GL_PIXEL_PACK_BUFFER, pbo);
    if (BindFramebuffer) BindFramebuffer(GL_READ_FRAMEBUFFER, fb);
    size_t n = (size_t)width * height * 4, done = 0;
    while (done < n) {
        ssize_t w = write(out_fd, pixels + done, n - done);
        if (w < 0) {
            if (errno == EINTR) continue;
            close(out_fd);
            out_fd = -1;
            return;
        }
        done += (size_t)w;
    }
}

static void before_swap(void)
{
    init();
    static int opened;
    if (!opened) {
        opened = 1;
        const char *out = getenv("STEP_OUT");
        const char *e;
        width = (e = getenv("STEP_W")) ? atoi(e) : 1920;
        height = (e = getenv("STEP_H")) ? atoi(e) : 1080;
        if (out) {
            out_fd = open(out, O_WRONLY);
            pixels = malloc((size_t)width * height * 4);
        }
    }
    double t = (double)vt_swap / 1e9;
    if (capturing(t)) {
        grab();
        if (log_f) {
            fprintf(log_f, "frame %llu %.6f %.3f\n", (unsigned long long)frame_no, t,
                    (double)(raw_now(CLOCK_MONOTONIC) - base_mono) / 1e9);
            fflush(log_f);
        }
    }
}

static void after_swap(void)
{
    pthread_mutex_lock(&lock);
    int64_t step = (int64_t)(1e9 / fps + 0.5);
    int64_t next = vt_swap + step;
    if (vt_floor > next) next = vt_floor;
    vt_swap = next;
    vt_floor = next;
    real_at_swap = raw_now(CLOCK_MONOTONIC);
    frame_no++;
    pthread_mutex_unlock(&lock);
    if (max_frames && frame_no >= max_frames) {
        if (log_f) fflush(log_f);
        if (out_fd >= 0) close(out_fd);
        _exit(0);
    }
}

void glXSwapBuffers(void *dpy, unsigned long drawable)
{
    static void (*real)(void *, unsigned long);
    if (!real) real = dlsym(RTLD_NEXT, "glXSwapBuffers");
    before_swap();
    real(dpy, drawable);
    after_swap();
}

void SDL_GL_SwapWindow(void *window)
{
    static void (*real)(void *);
    if (!real) real = dlsym(RTLD_NEXT, "SDL_GL_SwapWindow");
    before_swap();
    real(window);
    after_swap();
}

void *alcOpenDevice(const char *name)
{
    static void *(*real)(const char *);
    if (!real) real = dlsym(RTLD_NEXT, "alcOpenDevice");
    init();
    if (log_f) {
        fprintf(log_f, "sound %.6f\n", (double)vt_swap / 1e9);
        fflush(log_f);
    }
    return real(name);
}

void *alcCreateContext(void *device, const int *attrs)
{
    static void *(*real)(void *, const int *);
    if (!real) real = dlsym(RTLD_NEXT, "alcCreateContext");
    init();
    void *c = real(device, attrs);
    if (log_f) {
        fprintf(log_f, "context %.6f\n", (double)vnow() / 1e9);
        fflush(log_f);
    }
    return c;
}
