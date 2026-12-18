#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
import math, pathlib
from PIL import Image, ImageDraw, ImageFont
ROOT=pathlib.Path(__file__).resolve().parent.parent
COLOR="#f472b6"; NAME="Fusion and Fission Lab"; N=1687; HERO="torus"
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(s,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        try: return ImageFont.truetype(p,s)
        except Exception: pass
    return ImageFont.load_default()
def frame(t=0.0):
    img=Image.new("RGB",(1200,675),(7,11,22)); d=ImageDraw.Draw(img,"RGBA"); c=rgb(COLOR)
    for i in range(28): d.ellipse([880-i*14,-260+i*8,1420-i*14,280-i*8],fill=c+(7,))
    d.rounded_rectangle([48,44,230,88],22,outline=c,width=2); d.text((70,56),f"ARA {N}",font=font(24,True),fill=c)
    for i,l in enumerate(["EN","PT","ES"]):
        x=950+i*72; d.rounded_rectangle([x,44,x+60,88],22,fill=c if i==0 else (255,255,255,28))
        d.text((x+14,56),l,font=font(22,True),fill=(11,16,32) if i==0 else (238,242,255))
    words=NAME.split(); lines=[]; cur=""
    for w in words:
        if len(cur+" "+w)>24: lines.append(cur); cur=w
        else: cur=(cur+" "+w).strip()
    lines.append(cur)
    for i,l in enumerate(lines[:2]): d.text((48,120+i*64),l,font=font(54,True),fill=(238,242,255))
    d.rounded_rectangle([48,270,560,610],28,fill=(255,255,255,16),outline=(255,255,255,40))
    d.rounded_rectangle([592,270,1152,610],28,fill=(255,255,255,16),outline=(255,255,255,40))
    cx,cy=304,440; pulse=1+0.05*math.sin(t*6.28)
    if HERO in ("rings","torus","cloud"):
        for r,o in [(130,255),(95,170),(60,110)]: d.ellipse([cx-r*pulse,cy-r*0.72*pulse,cx+r*pulse,cy+r*0.72*pulse],outline=c+(o,),width=13)
    elif HERO=="gauge":
        d.arc([cx-150,cy-110,cx+150,cy+150],180,360,fill=(51,65,85),width=30)
        d.arc([cx-150,cy-110,cx+150,cy+150],180,180+130*pulse,fill=c,width=30)
        d.line([cx,cy,cx+95,cy-85],fill=(255,255,255),width=8)
    elif HERO=="fan":
        cols=[(239,68,68),(249,115,22),(250,204,21),(74,222,128),(56,189,248),(129,140,248),(232,121,249)]
        for i,col in enumerate(cols): d.polygon([(cx,cy+120),(cx-150+i*46,cy-130),(cx-108+i*46,cy-130)],fill=col+(215,))
    elif HERO=="tiles":
        for i in range(12):
            x=cx-165+(i%6)*56; y=cy-95+(i//6)*100
            d.rounded_rectangle([x,y,x+46,y+76],12,fill=[c,(56,189,248),(244,114,182),(250,204,21)][i%4]+(220,))
    elif HERO=="wall":
        for i in range(4): d.rounded_rectangle([cx-130+i*66,cy-120,cx-80+i*66,cy+120],10,fill=c+(240-i*45,))
    elif HERO=="mirrors":
        d.rounded_rectangle([cx-160,cy-125,cx+160,cy-105],9,fill=c); d.rounded_rectangle([cx-160,cy+105,cx+160,cy+125],9,fill=c)
        d.line([cx-110,cy+100,cx,cy-100,cx+110,cy+100],fill=(255,255,255),width=6)
    elif HERO=="track":
        d.arc([cx-190,cy-40,cx+190,cy+190],15,165,fill=c,width=13)
        d.rounded_rectangle([cx-58,cy-95+8*math.sin(t*6.28),cx+58,cy-38+8*math.sin(t*6.28)],16,fill=(226,232,240))
        d.rounded_rectangle([cx-58,cy-95+8*math.sin(t*6.28),cx,cy-38+8*math.sin(t*6.28)],16,fill=(239,68,68))
    else: # fiber
        pts=[(cx-200+ i*16, cy+int(95*math.sin(i/4.2+t*6.28))) for i in range(26)]
        d.line(pts,fill=(51,65,85),width=17); d.line(pts,fill=c,width=5)
    d.text((640,310),"RESULT",font=font(24,True),fill=(174,185,212))
    val="0.03306"
    d.text((640,350),val,font=font(72,True),fill=c)
    for i,w in enumerate([0.92,0.58,0.34]):
        y=470+i*44; d.rounded_rectangle([640,y,1100,y+18],9,fill=(255,255,255,28))
        d.rounded_rectangle([640,y,640+int(460*w*(0.85+0.15*math.sin(t*6.28+i))),y+18],9,fill=c+(235,))
    return img
def main():
    out=ROOT/"assets"; out.mkdir(exist_ok=True)
    frame(0.15).save(out/"print.png")
    frames=[frame(i/12) for i in range(12)]
    frames[0].save(out/"demo.gif",save_all=True,append_images=frames[1:],duration=110,loop=0)
    print("assets ok")
if __name__=="__main__": main()
