#!/bin/sh
# SuperTuxKart's settings for the recordings, in its folders under /home/sam/stk: the player sam,
# the internet off, and the effects SOURCES.md names (glow, bloom, dynamic lights and light
# scattering on; shadows, light shafts, depth of field, MLAA and SSAO off; the cheaper image based
# lighting), and no Christmas hats (by default the game puts them on in December). The game
# writes its config with every default on its first start; this then changes
# those. Runs inside the games image.
set -eu
export XDG_CONFIG_HOME=/home/sam/stk/config XDG_DATA_HOME=/home/sam/stk/data XDG_CACHE_HOME=/home/sam/stk/cache
C=$XDG_CONFIG_HOME/supertuxkart/config-0.10
if [ ! -f "$C/config.xml" ]; then
  Xvfb :4 -screen 0 1280x720x24 -nolisten tcp >/dev/null 2>&1 &
  xp=$!
  sleep 2
  DISPLAY=:4 timeout 40 /usr/games/supertuxkart --screensize=1280x720 -w >/dev/null 2>&1 || true
  kill $xp 2>/dev/null || true
fi
[ -f "$C/config.xml" ] || { echo "SuperTuxKart wrote no config"; exit 1; }
set_attr() { sed -i "s/ $1=\"[^\"]*\"/ $1=\"$2\"/" "$C/config.xml"; }
for a in enable_glow:true enable_bloom:true enable_light_shaft:false enable_dynamic_lights:true enable_dof:false \
  mlaa:false ssao:false light_scatter:true shadows_resolution:0 Degraded_IBL:true christmas-mode:2; do
  set_attr "${a%%:*}" "${a#*:}"
done
sed -i 's|<enable_internet value="[0-9]*" />|<enable_internet value="2" />|' "$C/config.xml"
cat > "$C/players.xml" <<'XML'
<?xml version="1.0"?>
<players version="1" >
    <current player="sam"/>
    <player name="sam" guest="false" use-frequency="1"
            icon-filename="" last-was-online="false"
            last-online-name="" remember-password="false"
            default-kart-color="0.000000">
    </player>
</players>
XML
grep -oE ' (enable_glow|enable_bloom|enable_light_shaft|enable_dynamic_lights|mlaa|ssao|light_scatter|shadows_resolution|Degraded_IBL)="[^"]*"|<enable_internet value="[0-9]*"' "$C/config.xml" | tr '\n' ' '
echo
