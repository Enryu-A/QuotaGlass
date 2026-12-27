#!/usr/bin/env python3
"""Generate the public README cover from the checked-in real macOS screenshot.

Developer-only dependency: Pillow and NumPy. No network or app/credential access.
Set --font to an available Inter Bold or equivalent system sans font.
"""
from argparse import ArgumentParser
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageFilter
import numpy as np
import subprocess

ROOT = Path(__file__).resolve().parents[1]
W,H=1600,800
def font_path():
    return subprocess.check_output(["fc-match","-f","%{file}","Inter:style=Bold"],text=True).strip()

def glow(base, x, y, cx, cy, sx, sy, color, power):
    a = np.exp(-(((x-cx)/sx)**2+((y-cy)/sy)**2)*2)*power
    return base*(1-a[...,None])+np.asarray(color)*a[...,None]

def download_button(label, output, fontfile, primary):
    # Two local raster links, no remotely hosted badges; 320 x 92 at 2x.
    factor=2
    img=Image.new("RGBA",(320*factor,92*factor))
    draw=ImageDraw.Draw(img)
    fill=(37,91,200,255) if primary else (23,39,79,255)
    border=(112,164,255,255) if primary else (123,153,210,255)
    draw.rounded_rectangle((2,2,638,182),radius=35,fill=fill,outline=border,width=2*factor)
    font=ImageFont.truetype(fontfile,32*factor)
    bbox=draw.textbbox((0,0),label,font=font)
    tw=bbox[2]-bbox[0]
    x=(640-(tw+48+24))//2
    y=91-(bbox[3]+bbox[1])/2
    arrow_y=91
    draw.line((x+24,arrow_y-18,x+24,arrow_y+17),fill="#FFFFFF",width=5)
    draw.line((x+10,arrow_y+5,x+24,arrow_y+19,x+38,arrow_y+5),fill="#FFFFFF",width=5,joint="curve")
    draw.text((x+72,y),label,font=font,fill="#FFFFFF")
    img.resize((320,92),Image.Resampling.LANCZOS).save(output,optimize=True)

def main():
    p=ArgumentParser();p.add_argument("--font",default=None);a=p.parse_args()
    y,x=np.mgrid[0:H,0:W].astype(np.float32)
    base=np.zeros((H,W,3),dtype=np.float32)+[6,12,27]
    base=glow(base,x,y,1150,405,1000,680,[28,46,103],.9)
    base=glow(base,x,y,255,665,670,520,[23,83,132],.46)
    base=glow(base,x,y,1460,50,650,460,[54,42,102],.58)
    # Restrained deterministic dither avoids visible banding in the gradient.
    base+=np.random.default_rng(14).uniform(-.65,.65,(H,W,1))
    img=Image.fromarray(np.uint8(np.clip(base,0,255))).convert("RGBA")
    d=ImageDraw.Draw(img)
    fontfile=a.font or font_path()
    f=ImageFont.truetype(fontfile,104)
    word="QuotaGlass"
    box=d.textbbox((0,0),word,font=f)
    tw=box[2]-box[0]
    icon=Image.open(ROOT/"windows/icons/app.ico").convert("RGBA").resize((88,88),Image.Resampling.LANCZOS)
    bx=(W-(88+28+tw))//2
    img.alpha_composite(icon,(bx,57))
    d=ImageDraw.Draw(img)
    d.text((bx+116,101-(box[1]+box[3])/2),word,font=f,fill="#F4F7FF")
    # Real released macOS screenshot: crop outside the right-hand deep-blue card.
    src=Image.open(ROOT/"docs/backgrounds.webp").convert("RGBA")
    assert src.size==(1688,436), "Screenshot changed; recheck crop before regenerating"
    card=src.crop((877,26,1663,414))
    mask=Image.new("L",card.size); ImageDraw.Draw(mask).rounded_rectangle((0,0,card.width-1,card.height-1),radius=47,fill=255)
    card.putalpha(mask)
    cw=1120; ch=round(cw*card.height/card.width); card=card.resize((cw,ch),Image.Resampling.LANCZOS)
    px=(W-cw)//2; py=198
    shadow=Image.new("RGBA",img.size); s=ImageDraw.Draw(shadow);s.rounded_rectangle((px-2,py+21,px+cw+2,py+ch+25),radius=69,fill=(0,0,0,175))
    img.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(32)))
    img.alpha_composite(card,(px,py))
    # No feature or metric is baked into the cover except the screenshot itself.
    out=ROOT/"docs/readme/cover.png"
    out.parent.mkdir(parents=True,exist_ok=True)
    img.convert("RGB").save(out,optimize=True)
    print(out.relative_to(ROOT),out.stat().st_size)
    download_button("Windows x64",out.parent/"download-windows.png",fontfile,True)
    download_button("macOS arm64",out.parent/"download-macos.png",fontfile,False)
if __name__=="__main__": main()
