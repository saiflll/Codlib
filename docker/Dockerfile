FROM ubuntu:22.04

ENV DEBIAN_FRONTEND=noninteractive
ENV DISPLAY=:1
ENV NOVNC_PASSWORD=""
ENV NYXEDIT_RES=1400x900x24

RUN apt-get update && apt-get install -y --no-install-recommends \
    xvfb fluxbox x11vnc novnc websockify \
    wmctrl x11-utils \
    wget curl ca-certificates sudo \
    tini \
    && rm -rf /var/lib/apt/lists/*

ARG NYXEDIT_DEB=NyxEdit_1.3.0_amd64_ubuntu-22.04.deb
ADD https://github.com/saiflll/NyxEdit/releases/download/v1.3.3/${NYXEDIT_DEB} /tmp/nyxedit.deb
RUN apt-get update && apt-get install -y --no-install-recommends \
    libayatana-appindicator3-1 libwebkit2gtk-4.1-0 librsvg2-common libgtk-3-0 \
    && apt-get install -y /tmp/nyxedit.deb \
    && rm -f /tmp/nyxedit.deb \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -s /bin/bash nyx && mkdir -p /home/nyx/.config
USER nyx

COPY --chown=nyx:nyx entrypoint.sh /entrypoint.sh
COPY index.html /index.html
RUN chmod +x /entrypoint.sh

EXPOSE 6080 5900

ENTRYPOINT ["/usr/bin/tini", "--", "/entrypoint.sh"]
