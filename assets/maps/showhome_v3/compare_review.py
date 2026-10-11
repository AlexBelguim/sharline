"""Before/after review sheets from two render_review.py output folders (same named eye-level cameras).

  python compare_review.py <before_dir> <after_dir> <out_dir>

Writes one JPG per group of views (before on the left, after on the right) plus an index of the pairs.
"""
import sys
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
GROUPS={
    'street':['street_drive','south_drive','cross_street','aerial'],
    'houses':['drive_west_front','drive_east_front','party_seam','west_garden'],
    'gardens':['east_garden','west_garden'],
    'interiors':['living_room','kitchen','hall_stair','landing','upstairs'],
    'details':['kerb_corner','porch'],
}
EXTRAS=['kitchen_run','kitchen_sink','lockups','side_sw','side_nw','side_se','side_ne','greenhouse_in','downpipe_foot','seam_drive_close',
        'gable_corner_close','sw_play','nw_vegetable','se_deck','se_arbour','ne_overgrown','street_cars','estate_car']
def font(n):
    for f in ('C:/Windows/Fonts/segoeuib.ttf','C:/Windows/Fonts/arialbd.ttf'):
        if Path(f).exists():return ImageFont.truetype(f,n)
    return ImageFont.load_default()
def main():
    before,after,out=(Path(a) for a in sys.argv[1:4]);out.mkdir(parents=True,exist_ok=True);W=900
    for group,names in GROUPS.items():
        rows=[n for n in names if (before/(n+'.png')).exists() and (after/(n+'.png')).exists()]
        if not rows:continue
        th=int(W*800/1280);sheet=Image.new('RGB',(2*W+30,len(rows)*(th+46)+60),'#1d2125');d=ImageDraw.Draw(sheet)
        d.text((12,12),'SHOWHOME v3 CORE  |  '+group.upper()+'  |  before (left) / after (right), eye level 1.7 m',font=font(24),fill='#e8e2d4')
        for i,n in enumerate(rows):
            y=60+i*(th+46);d.text((12,y),n.replace('_',' '),font=font(20),fill='#b9c7a8')
            for k,src in enumerate((before,after)):
                im=Image.open(src/(n+'.png')).convert('RGB').resize((W,th),Image.LANCZOS);sheet.paste(im,(10+k*(W+10),y+30))
        sheet.save(out/('before_after_'+group+'.jpg'),quality=86,optimize=True);print('SHEET',group,len(rows))
def extras(after,out):
    """After-only views (new places and the playtest fixes), two per row, eight per sheet."""
    names=[n for n in EXTRAS if (after/(n+'.png')).exists()]
    W=900;th=int(W*800/1280)
    for part in range(0,len(names),8):
        chunk=names[part:part+8];rows=(len(chunk)+1)//2
        sheet=Image.new('RGB',(2*W+30,rows*(th+46)+60),'#1d2125');d=ImageDraw.Draw(sheet)
        d.text((12,12),'SHOWHOME v3 CORE  |  AFTER  |  kitchens, garages, sides, gardens, details',font=font(24),fill='#e8e2d4')
        for i,n in enumerate(chunk):
            x=10+(i%2)*(W+10);y=60+(i//2)*(th+46);d.text((x,y),n.replace('_',' '),font=font(20),fill='#b9c7a8')
            sheet.paste(Image.open(after/(n+'.png')).convert('RGB').resize((W,th),Image.LANCZOS),(x,y+30))
        name='after_%d.jpg'%(part//8+1);sheet.save(out/name,quality=84,optimize=True);print('SHEET',name,len(chunk))
if __name__=='__main__':
    main();extras(Path(sys.argv[2]),Path(sys.argv[3]))
