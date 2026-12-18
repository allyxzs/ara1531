#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#34d399"; ACC2="#fbbf24"
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),(7,11,20)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H): d.line([(0,y),(W,y)],fill=(7+int(10*y/H),11+int(14*y/H),20+int(22*y/H)))
    d.ellipse([-160,-200,430,330],fill=hx(ACC)+(52,)); d.ellipse([830,430,1370,920],fill=hx(ACC2)+(42,))
    d.rounded_rectangle([48,36,640,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),"ARA 1531 - Property Title Notebook",font=font(25,True),fill=(238,244,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACC) if i==0 else (255,255,255,20))
        d.text((x+15,52),lab,font=font(20,True),fill=(8,12,24) if i==0 else (220,235,250))
    d.text((52,118),"Deed folder tabs",font=font(31,True),fill=(240,248,255))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,15),outline=(255,255,255,50),width=2)
    hero="tabs"
    if hero=="stamp":
        for i,lab in enumerate(["READY","PENDING","REGISTRY"]):
            x=100+i*190; y=300+int(18*math.sin(t*6+i))
            d.rounded_rectangle([x,y,x+170,y+92],16,outline=hx(ACC) if i%2==0 else hx(ACC2),width=6)
            d.text((x+18,y+32),lab,font=font(23,True),fill=hx(ACC) if i%2==0 else hx(ACC2))
        d.line([(100,540),(650,540)],fill=(255,255,255,90),width=3)
    elif hero=="tabs":
        for i,lab in enumerate(["Registry","Liens","Tax","Seller"]):
            x=86+i*148; d.rounded_rectangle([x,250,x+136,322],18,fill=hx(ACC) if i==0 else hx(ACC2) if i==1 else (255,255,255,55))
            d.text((x+14,274),lab,font=font(20,True),fill=(6,20,14))
        d.rounded_rectangle([86,322,662,640],22,fill=(255,255,255,22),outline=(255,255,255,70))
        for i in range(4): d.line([(126,390+i*58),(610-int(60*t) if i==1 else 610,390+i*58)],fill=(255,255,255,120),width=8)
    elif hero=="blueprint":
        for gx in range(80,700,40): d.line([(gx,200),(gx,670)],fill=hx(ACC)+(45,))
        for gy in range(200,690,40): d.line([(70,gy),(680,gy)],fill=hx(ACC)+(45,))
        d.line([(150,420),(375,240),(600,420)],fill=hx(ACC),width=12); d.rectangle([215,420,535,640],outline=hx(ACC2),width=10)
        d.rectangle([340,520,415,640],fill=hx(ACC)); d.ellipse([470,450,530,510],outline=(255,255,255),width=6)
    elif hero=="scaffold":
        for x in (150,600): d.line([(x,240),(x,650)],fill=hx(ACC),width=14)
        for i,y in enumerate((300,430,560)):
            d.line([(120,y),(630,y)],fill=hx(ACC2),width=10)
            d.ellipse([170+i*170+int(24*t),y-34,226+i*170+int(24*t),y+22],fill=hx(ACC),outline=(255,255,255),width=3)
        d.line([(150,650),(600,300)],fill=(255,255,255,110),width=7)
    else:
        cx,cy,r=375,430,165
        pts=[(cx+r*math.cos(math.radians(22.5+45*i)),cy+r*math.sin(math.radians(22.5+45*i))) for i in range(8)]
        d.polygon(pts,fill=hx(ACC),outline=(255,255,255)); d.text((cx-82,cy-34),"STOP",font=font(58,True),fill=(26,18,0))
        d.rectangle([cx-14,cy+r,cx+14,680],fill=(220,230,240))
    cards=[("Documents","demo"),("Red flags","EN/PT/ES"),("Essential set","127.0.0.1")]
    for i,(lab,val) in enumerate(cards):
        y=180+i*132; d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACC)); d.text((762,y+48),val,font=font(36,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    fr=[frame(i/11) for i in range(12)]
    fr[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=fr[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
