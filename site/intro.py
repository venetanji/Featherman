"""Inline the original Hagao sprites and their Cocos keyframes before WASM loads."""
import base64
from pathlib import Path
import sys
import xml.etree.ElementTree as ET

art = Path(__file__).resolve().parents[1] / "cocosstudio"
scene = ET.parse(art / "intro.csd")
animation = scene.find(".//Animation")
frames = int(animation.get("Duration"))
nodes = {node.get("Name"): node for node in scene.iter("AbstractNodeData")}
styles = []


def animate(node, prop, transform):
    track = animation.find(f"Timeline[@ActionTag='{node.get('ActionTag')}'][@Property='{prop}']")
    name = "hagao" + node.get("ActionTag")
    keys = "".join(f"{int(k.get('FrameIndex')) * 100 / frames:g}%{{{transform(k)}}}" for k in track)
    # Hold the last pose for the rest of the two-second scene.
    styles.append(f"@keyframes {name}{{{keys}100%{{{transform(track[-1])}}}}}")
    return name


def sprite(node, motion):
    data = (art / node.find("FileData").get("Path")).read_bytes()
    src = base64.b64encode(data).decode("ascii")
    w, h = (float(node.find("Size").get(axis)) for axis in "XY")
    return (f'<g style="animation-name:{motion}"><image x="{-w/2}" y="{-h/2}" '
            f'width="{w}" height="{h}" href="data:image/png;base64,{src}"/></g>')


def moving(node):
    return sprite(node, animate(node, "Position", lambda key:
        f"transform:translate({key.get('X')}px,{-float(key.get('Y'))}px)"))


logo = nodes["logo_hagao_4"]
studio = nodes["Studio"]
pos = studio.find("Position")
wordmark = moving(nodes["text"])
letters = "".join(moving(n) for n in studio.find("Children"))
bounce = animate(logo, "Scale", lambda key: f"transform:scale({key.get('X')})")
# The name rises behind the black mask. Coordinates in Cocos increase upwards.
svg = f'''<svg viewBox="-250 -275 500 550" aria-hidden="true">
<style>{''.join(styles)}</style>
{wordmark}
<rect x="-322" y="143.6" width="552" height="120" fill="black"/>
<g transform="translate(0 {-float(logo.find('Position').get('Y'))})">{sprite(logo, bounce)}</g>
<g transform="translate({pos.get('X')} {-float(pos.get('Y'))})">{letters}</g>
</svg>'''
page = Path(sys.argv[1])
page.write_text(page.read_text().replace("<!-- intro.csd -->", svg))
