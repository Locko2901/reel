# check=skip=InvalidDefaultArgInFrom
# UBUNTU has no default: OBS packages only its newest Ubuntu, the pin's linux_ubuntu.
ARG UBUNTU
FROM ubuntu:${UBUNTU}
# OBS_DEB: the package in the context, which make desktop-obs-image fetches through fetch-obs.sh.
ARG OBS_DEB
ARG OBS_SHA256
ENV DEBIAN_FRONTEND=noninteractive
RUN --mount=type=bind,source=${OBS_DEB},target=/tmp/obs.deb \
    apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && echo "$OBS_SHA256  /tmp/obs.deb" | sha256sum -c - \
    && apt-get install -y --no-install-recommends /tmp/obs.deb \
        libwebkit2gtk-4.1-0 libayatana-appindicator3-1 librsvg2-common libgl1-mesa-dri \
        xvfb xauth x11-utils xdotool trayer dbus dbus-x11 pulseaudio pulseaudio-utils \
        ffmpeg python3 imagemagick fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/* \
    && obs --version && test -x /usr/local/bin/obs
RUN mkdir -m 1777 /tmp/home /out
ENV REEL_FFMPEG=ffmpeg \
    REEL_FFPROBE=ffprobe
