#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic) — courthouse columns, amber on slate."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
def font(s,b=False,serif=False):
    names=(["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"] if serif
           else ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"])
    p=names[0] if b else names[1]
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
BG=(11,15,22); BG2=(24,20,12); AMBER="#f59e0b"; AMBER2="#fbbf24"
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=tuple(int(BG[i]+(BG2[i]-BG[i])*y/H) for i in range(3)))
    for cx,cy,r in [(600,40,420),(1150,700,300)]:
        d.ellipse([cx-r,cy-r,cx+r,cy+r],fill=hx(AMBER)+(24,))
    d.rounded_rectangle([48,34,660,92],28,fill=(245,158,11,20),outline=hx(AMBER)+(120,))
    d.text((72,49),"ARA 1599 \u00b7 Central Justice Hub",font=font(25,True,True),fill=(255,248,225))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,34,x+60,92],28,fill=hx(AMBER2) if i==0 else (245,158,11,26))
        d.text((x+16,50),lab,font=font(20,True),fill=(28,18,4) if i==0 else (243,234,210))
    d.text((52,112),"99 agents \u00b7 justice catalog 15xx",font=font(31,True,True),fill=(255,248,225))
    hero(d,t)
    for i,(lab,val) in enumerate([("AGENTS / AGENTES","99"),("THEMES / TEMAS","15"),("GO \u00b7 TS \u00b7 PY \u00b7 RUST","25\u00b725\u00b725\u00b724")]):
        y=180+i*132; d.rounded_rectangle([790,y,1152,y+112],28,fill=(245,158,11,18),outline=hx(AMBER)+(110,))
        d.text((818,y+18),lab,font=font(18,True),fill=hx(AMBER2)); d.text((818,y+48),val,font=font(34,True,True),fill=(255,255,255))
    return img
def hero(d,t):
    # pediment + columns + steps
    d.polygon([(110,300),(400,190),(690,300)],outline=hx(AMBER),width=5)
    d.ellipse([388,238,412,262],fill=hx(AMBER2))
    d.rectangle([110,308,690,322],fill=hx(AMBER))
    for i in range(6):
        x=140+i*96
        d.rectangle([x,336,x+34,540],fill=(245,158,11,70),outline=hx(AMBER2),width=2)
        d.rectangle([x-6,330,x+40,340],fill=hx(AMBER2))
        d.rectangle([x-6,536,x+40,546],fill=hx(AMBER2))
    d.rectangle([100,556,700,570],fill=hx(AMBER))
    d.rectangle([80,578,720,590],fill=(217,119,6,170))
    d.rectangle([58,598,742,610],fill=(217,119,6,110))
    names=["Consumer","Work","Family","Civic","Process","Housing","Creators","Inclusion"]
    for i,nm in enumerate(names):
        x=84+(i%4)*164; y=630+(i//4)*44
        d.rounded_rectangle([x,y,x+150,y+36],18,fill=(245,158,11,22),outline=hx(AMBER)+(200,),width=2)
        d.text((x+14,y+8),nm,font=font(17,True),fill=(255,248,225))
    sx=120+int(560*t); d.ellipse([sx-9,286,sx+9,304],fill=(255,255,255))
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    fr=[frame(i/11) for i in range(12)]
    fr[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=fr[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
