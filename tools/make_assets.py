#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
ROOT=Path(__file__).resolve().parent.parent; ASSETS=ROOT/"assets"
BG=(18, 13, 36); PANEL=(30, 23, 56)
ACC=(167, 139, 250); TEXT=(244,241,234); MUTED=(205,198,184)
CARDS=[('Logistics SLA', 96, 'renews in 9d · notice closed'), ('Cloud hosting', 91, 'renews in 18d · notice closed'), ('CRM licenses', 63, 'renews in 45d · 2 clauses'), ('Support retainer', 57, 'renews in 75d · 3 clauses'), ('Cleaning service', 27.5, 'renews in 120d · on track'), ('Office lease', 20, 'renews in 210d · on track')]; STATS=[('6', 'Contracts watched'), ('26450', 'Monthly exposure'), ('4', 'Urgent alerts'), ('9', 'Tasks generated')]
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if Path(p).exists() else ImageFont.load_default()
def frame(w=1280,h=800,sweep=0.0):
    img=Image.new("RGB",(w,h),BG); d=ImageDraw.Draw(img,"RGBA")
    d.ellipse([w-520,-280,w+180,320],fill=ACC+(70,)); d.ellipse([-280,420,340,880],fill=ACC+(45,))
    d.rounded_rectangle([48,40,116,108],18,fill=PANEL,outline=ACC,width=3)
    d.text((82,58),"63",font=font(26,True),fill=ACC,anchor="ma")
    d.text((136,42),"ARA 1263 · Commercial Contract Assistant",font=font(30,True),fill=TEXT)
    d.text((138,94),"Renewal automation timeline · EN / PT / ES",font=font(20),fill=MUTED)
    x=w-262; d.rounded_rectangle([x,44,x+214,90],23,fill=PANEL,outline=ACC,width=2)
    for i,lab in enumerate(["EN","PT","ES"]):
        bx=x+8+i*68
        if i==0: d.rounded_rectangle([bx,50,bx+60,84],17,fill=ACC); d.text((bx+30,58),lab,font=font(17,True),fill=(20,16,28),anchor="ma")
        else: d.text((bx+30,58),lab,font=font(17,True),fill=MUTED,anchor="ma")
    sw=(w-96-48)//4
    for i,(v,k) in enumerate(STATS):
        x=48+i*(sw+16); d.rounded_rectangle([x,140,x+sw,238],20,fill=PANEL,outline=ACC,width=2)
        d.text((x+20,156),v,font=font(34,True),fill=ACC); d.text((x+20,204),k,font=font(16),fill=MUTED)
    cw=(w-96-32)//3
    for i,(name,score,detail) in enumerate(CARDS[:6]):
        x=48+(i%3)*(cw+16); y=268+(i//3)*196
        d.rounded_rectangle([x,y,x+cw,y+178],22,fill=PANEL,outline=(255,255,255,60),width=2)
        d.text((x+20,y+16),name[:30],font=font(20,True),fill=TEXT)
        d.text((x+20,y+48),str(score),font=font(44,True),fill=ACC)
        d.rounded_rectangle([x+20,y+112,x+cw-20,y+124],6,fill=(0,0,0,140))
        d.rounded_rectangle([x+20,y+112,x+20+(cw-40)*min(100,float(score))/100,y+124],6,fill=ACC)
        d.text((x+20,y+136),detail[:44],font=font(15),fill=MUTED)
    if sweep>0:
        sx=48+sweep*(w-96); d.line([sx,250,sx,660],fill=ACC+(120,),width=4)
    d.text((48,724),"Local only · 127.0.0.1:12630 · fictional demo data",font=font(17),fill=MUTED)
    return img
def main():
    ASSETS.mkdir(exist_ok=True); frame().save(ASSETS/"print.png")
    frames=[frame(sweep=i/23).resize((768,480)).convert("P",palette=Image.ADAPTIVE,colors=128) for i in range(24)]
    frames[0].save(ASSETS/"demo.gif",save_all=True,append_images=frames[1:],duration=100,loop=0)
    print("wrote",ASSETS/"print.png","and",ASSETS/"demo.gif")
if __name__=="__main__": main()
