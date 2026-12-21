# The games the sample library was recorded from, with no network at run time: SuperTuxKart 1.4
# and 0 A.D. Alpha 26 from Ubuntu 24.04 at the versions SOURCES.md names, what Xonotic's Linux
# build needs (the game itself comes from its own zip), Xvfb and Mesa's software renderer, ffmpeg,
# and stepclock built in.
FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
      xvfb xauth x11-utils xdotool mesa-utils libgl1-mesa-dri libglx-mesa0 libegl1 libgl1 \
      libsdl2-2.0-0 libtheora0 libvorbisenc2 libogg0 libjpeg-turbo8 libpng16-16t64 libcurl4t64 libfreetype6 \
      supertuxkart=1.4+dfsg-3ubuntu1 supertuxkart-data=1.4+dfsg-3ubuntu1 0ad=0.0.26-6ubuntu0.24.04.1 0ad-data=0.0.26-1 \
      ffmpeg unzip ca-certificates python3 gcc libc6-dev \
    && rm -rf /var/lib/apt/lists/*
COPY stepclock.c /tmp/stepclock.c
RUN gcc -O2 -shared -fPIC -o /usr/local/lib/stepclock.so /tmp/stepclock.c -ldl -lpthread && rm /tmp/stepclock.c
RUN userdel -r ubuntu 2>/dev/null; useradd -u 1000 -m sam
