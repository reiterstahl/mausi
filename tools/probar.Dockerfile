# Wine con dos monitores virtuales 4K, uno vertical y otro horizontal.
FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
RUN apt-get update && apt-get install -y --no-install-recommends \
      wine wine64 xvfb xauth libgl1-mesa-dri libglx-mesa0 libegl1 imagemagick xdotool fonts-dejavu-core libxcomposite1 \
    && rm -rf /var/lib/apt/lists/*
# Wine no trae Segoe UI y DirectWrite no la reemplaza: DejaVu ocupa su nombre en las pruebas.
RUN apt-get update && apt-get install -y --no-install-recommends python3-fonttools \
    && rm -rf /var/lib/apt/lists/* && python3 -c "from fontTools.ttLib import TTFont; \
f = TTFont('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'); \
[f['name'].setName('SegoeUI' if n.nameID == 6 else 'Segoe UI', n.nameID, n.platformID, n.platEncID, n.langID) \
 for n in list(f['name'].names) if n.nameID in (1, 4, 6, 16)]; \
f.save('/usr/share/fonts/truetype/segoe-de-prueba.ttf')"
# Sin la parte de 32 bits, Wine queda a medio crear y ve un solo monitor.
RUN dpkg --add-architecture i386 && apt-get update \
    && apt-get install -y --no-install-recommends wine32:i386 && rm -rf /var/lib/apt/lists/*
RUN apt-get update && apt-get install -y --no-install-recommends \
      xserver-xorg-core xserver-xorg-video-dummy x11-xserver-utils openbox && rm -rf /var/lib/apt/lists/*
ENV HOME=/casa WINEDEBUG=-all
RUN mkdir -p /casa
COPY xorg.conf /etc/mouser-xorg.conf
