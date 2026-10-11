"""REFERENCE_BOARD.jpg: openly licensed photos per landmark, key notes, numbered credits.

usage: python -I make_board.py <commons_img_dir> <panorama_views_dir> <out.jpg> <credits.json>
"""
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

sys.stdout.reconfigure(encoding='utf-8')
CI, PV, OUT, CRED = sys.argv[1:5]

# (file, dir, title on Commons / source, author, licence, url)
P = {
    'th16': ('Wervik_Sint_Maartensplein_16_-_145644_-_onroerenderfgoed.jpg', CI, 'Wervik Sint Maartensplein 16 - 145644 - onroerenderfgoed',
             'Eelkje Vanderhispallie (Onroerend Erfgoed)', 'CC BY 4.0',
             'https://commons.wikimedia.org/wiki/File:Wervik_Sint_Maartensplein_16_-_145644_-_onroerenderfgoed.jpg'),
    'smp13': ('Wervik_Sint_Maartensplein_13_-_145643_-_onroerenderfgoed.jpg', CI, 'Wervik Sint Maartensplein 13 - 145643 - onroerenderfgoed',
              'Eelkje Vanderhispallie (Onroerend Erfgoed)', 'CC BY 4.0',
              'https://commons.wikimedia.org/wiki/File:Wervik_Sint_Maartensplein_13_-_145643_-_onroerenderfgoed.jpg'),
    'smp6': ('Wervik_SintMaartensplein_6_-_145645_-_onroerenderfgoed.jpg', CI, 'Wervik SintMaartensplein 6 - 145645 - onroerenderfgoed',
             'Eelkje Vanderhispallie (Onroerend Erfgoed)', 'CC BY 4.0',
             'https://commons.wikimedia.org/wiki/File:Wervik_SintMaartensplein_6_-_145645_-_onroerenderfgoed.jpg'),
    'smp11': ('Wervik_Sint-Maartensplein_11-12_-_145642_-_onroerenderfgoed.jpg', CI, 'Wervik Sint-Maartensplein 11-12 - 145642 - onroerenderfgoed',
              'Eelkje Vanderhispallie (Onroerend Erfgoed)', 'CC BY 4.0',
              'https://commons.wikimedia.org/wiki/File:Wervik_Sint-Maartensplein_11-12_-_145642_-_onroerenderfgoed.jpg'),
    'ch1': ('00_Wervik_-_Sint-Medarduskerk_1.JPG', CI, '00 Wervik - Sint-Medarduskerk 1', 'Jean-Pol Grandmont', 'CC BY 3.0',
            'https://commons.wikimedia.org/wiki/File:00_Wervik_-_Sint-Medarduskerk_1.JPG'),
    'ch2': ('00_Wervik_-_Sint-Medarduskerk_2.JPG', CI, '00 Wervik - Sint-Medarduskerk 2', 'Jean-Pol Grandmont', 'CC BY 3.0',
            'https://commons.wikimedia.org/wiki/File:00_Wervik_-_Sint-Medarduskerk_2.JPG'),
    'chR': ('Wervik_Sint-Medarduskerk_R01.jpg', CI, 'Wervik Sint-Medarduskerk R01', 'Marc Ryckaert', 'CC BY-SA 4.0',
            'https://commons.wikimedia.org/wiki/File:Wervik_Sint-Medarduskerk_R01.jpg'),
    'pLei': ('leiestraat_w.jpg', PV, 'Panoramax picture 3faf9861 (perspective crop, Leiestraat looking west)',
             'Metropole Europeenne de Lille', 'Licence Ouverte 2.0 (etalab-2.0)',
             'https://api.panoramax.xyz/#focus=pic&pic=3faf9861-38f6-451a-a3ef-09be02e0cb9f'),
    'pSteen': ('steenakker_n.jpg', PV, 'Panoramax picture 2e3cf982 (perspective crop, Steenakker looking north)', 'Mizuna',
               'CC BY-SA 4.0', 'https://api.panoramax.xyz/#focus=pic&pic=2e3cf982-2106-497a-9fb8-3773f2c3fa4e'),
    'st15': ('Wervik_Steenakker_1-5_-_145662_-_onroerenderfgoed.jpg', CI, 'Wervik Steenakker 1-5 - 145662 - onroerenderfgoed',
             'Eelkje Vanderhispallie (Onroerend Erfgoed)', 'CC BY 4.0',
             'https://commons.wikimedia.org/wiki/File:Wervik_Steenakker_1-5_-_145662_-_onroerenderfgoed.jpg'),
    'st37': ('Wervik_Steenakker_37_-_145665_-_onroerenderfgoed.jpg', CI, 'Wervik Steenakker 37 - 145665 - onroerenderfgoed',
             'Eelkje Vanderhispallie (Onroerend Erfgoed)', 'CC BY 4.0',
             'https://commons.wikimedia.org/wiki/File:Wervik_Steenakker_37_-_145665_-_onroerenderfgoed.jpg'),
    'pBrS': ('bridge_s.jpg', PV, 'Panoramax picture 5e189363 (perspective crop, road bridge looking south)',
             'Metropole Europeenne de Lille', 'Licence Ouverte 2.0 (etalab-2.0)',
             'https://api.panoramax.xyz/#focus=pic&pic=5e189363-d7fc-496d-bed5-91d9bfe2cf9a'),
    'pBrN': ('bridge_n.jpg', PV, 'Panoramax picture 5e189363 (perspective crop, road bridge looking north-west)',
             'Metropole Europeenne de Lille', 'Licence Ouverte 2.0 (etalab-2.0)',
             'https://api.panoramax.xyz/#focus=pic&pic=5e189363-d7fc-496d-bed5-91d9bfe2cf9a'),
    'vSud': ('Verwik-Sud_vue_sur_l_glise_Saint-M_dard_Wervik_Belgique_.jpg', CI,
             "Verwik-Sud vue sur l'eglise Saint-Medard Wervik (Belgique)", 'Pierre Andre Leclercq', 'CC BY-SA 2.0',
             'https://commons.wikimedia.org/wiki/File:Verwik-Sud_vue_sur_l%27%C3%A9glise_Saint-M%C3%A9dard_Wervik_(Belgique),.jpg'),
    'sta2': ('Station_Wervik_2.jpg', CI, 'Station Wervik 2', 'Japplemedia', 'CC BY-SA 4.0',
             'https://commons.wikimedia.org/wiki/File:Station_Wervik_2.jpg'),
    'sta1': ('Station_Wervik_1.jpg', CI, 'Station Wervik 1', 'Japplemedia', 'CC BY-SA 4.0',
             'https://commons.wikimedia.org/wiki/File:Station_Wervik_1.jpg'),
    'staS': ('Spoorwegstation_met_inbegrip_van_sanitair_huis_-_334257_-_onroerenderfgoed.jpg', CI,
             'Spoorwegstation met inbegrip van sanitair huis - 334257 - onroerenderfgoed', 'Jo De Schepper (Onroerend Erfgoed)',
             'CC BY 4.0', 'https://commons.wikimedia.org/wiki/File:Spoorwegstation_met_inbegrip_van_sanitair_huis_-_334257_-_onroerenderfgoed.jpg'),
    'rf6': ('Wervik_Belgique_Sint_Medarduskerk._6_.JPG', CI, 'Wervik (Belgique) Sint Medarduskerk. (6)', 'Pierre Andre Leclercq',
            'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Wervik_(Belgique)_Sint_Medarduskerk._(6).JPG'),
    'lys2': ('La_Lys_la_fronti_re_franco-belge_Verwik-Sud_2_.jpg', CI, 'La Lys a la frontiere franco-belge Verwik-Sud (2)',
             'Pierre Andre Leclercq', 'CC BY-SA 4.0',
             'https://commons.wikimedia.org/wiki/File:La_Lys_%C3%A0_la_fronti%C3%A8re_franco-belge_Verwik-Sud_(2).jpg'),
    'tor': ('Wervik_Leiestraat_24_Eclectisch_torentje_-_346834_-_onroerenderfgoed.jpg', CI,
            'Wervik Leiestraat 24 Eclectisch torentje - 346834 - onroerenderfgoed', 'Jo De Schepper (Onroerend Erfgoed)', 'CC BY 4.0',
            'https://commons.wikimedia.org/wiki/File:Wervik_Leiestraat_24_Eclectisch_torentje_-_346834_-_onroerenderfgoed.jpg'),
    'leie15': ('De_Sint-Medarduskerk_aan_de_Leie_in_Wervik.jpg', CI, 'De Sint-Medarduskerk aan de Leie in Wervik', 'Spotter2',
               'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:De_Sint-Medarduskerk_aan_de_Leie_in_Wervik.jpg'),
    'tab': ('Het_Nationaal_Tabaksmuseum_in_Wervik.jpg', CI, 'Het Nationaal Tabaksmuseum in Wervik', 'ThomasWervik', 'CC BY-SA 4.0',
            'https://commons.wikimedia.org/wiki/File:Het_Nationaal_Tabaksmuseum_in_Wervik.jpg'),
    'mill1': ('Wervik_moulin_de_briques_Briekenmolen_01.jpg', CI, 'Wervik, moulin de briques, Briekenmolen 01', 'Etienne5962',
              'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Wervik,_moulin_de_briques,_Briekenmolen_01.jpg'),
    'mill2': ('Wervik_Moulin_de_briques_et_Parc_Briekenmolen_Park.jpg', CI, 'Wervik, Moulin de briques et Parc, Briekenmolen & Park',
              'Etienne5962', 'CC BY-SA 4.0',
              'https://commons.wikimedia.org/wiki/File:Wervik,_Moulin_de_briques_et_Parc,_Briekenmolen_%26_Park.jpg'),
    'bal2': ('Le_balloken_2.jpg', CI, 'Le balloken 2', 'Etienne5962', 'CC BY-SA 4.0',
             'https://commons.wikimedia.org/wiki/File:Le_balloken_2.jpg'),
    'balP': ('Wervik_la_lys_l_glise_-_vue_depuis_le_pont_menant_l_le_de_balloken_.jpg', CI,
             'Wervik, la lys, l\'eglise - vue depuis le pont menant a l\'ile "de balloken"', 'Etienne5962', 'CC BY-SA 4.0',
             'https://commons.wikimedia.org/wiki/File:Wervik,_la_lys,_l%27%C3%A9glise_-_vue_depuis_le_pont_menant_%C3%A0_l%27%C3%AEle_%22de_balloken%22.jpg'),
    'balB': ('The_Bridge_61819575_.jpeg', CI, 'The Bridge (61819575)', 'Wim Vandenbussche', 'CC BY-SA 3.0',
             'https://commons.wikimedia.org/wiki/File:The_Bridge_(61819575).jpeg'),
    'balA': ('De_Balokken_ANB.jpg', CI, 'De Balokken ANB', 'FrDr', 'CC BY-SA 4.0',
             'https://commons.wikimedia.org/wiki/File:De_Balokken_ANB.jpg'),
}
SECTIONS = [
    ('1  Town hall & Sint-Maartensplein', ['th16', 'smp13', 'smp6', 'smp11'],
     ['Long white classicist front: 2 tall storeys, ~13 bays + a 3-storey corner wing; slate hipped roof.',
      'L-shaped corner block: ~32 m on the square, ~21 m on Leiestraat; cornice 9.5-10 m, ridge 12-14 m.',
      'Small square (~50 x 40 m) with a low fountain basin, bollards with chains, sett paving.']),
    ('2  Sint-Medarduskerk', ['ch1', 'ch2', 'pLei', 'chR'],
     ['Pale stone Gothic hall church, 78 x 45 m; west tower ~9.5 m square, shaft to ~42 m, corner pinnacles,',
      'octagonal stage and stone spire (DSM top 72 m). Nave ridge ~25 m. Big polygonal apse with flying',
      'buttresses facing the bridgehead. THE skyline marker: seen from everywhere on the map.']),
    ('3  Steenakker (the big square)', ['pSteen', 'st15', 'st37'],
     ['Open paved square ~100 x 60 m: grey setts, sand-coloured gravel beds, young trees, bollards.',
      'North side: yellow-brick neo-Gothic chapel with a slim bell turret; red-brick stepped gables (Steenakker 1-5).',
      'Corner buildings in pale yellow brick (Steenakker 37). Good second square for the hot zone.']),
    ('4  Road bridge (Brug van Wervik)', ['pBrS', 'pBrN', 'vSud'],
     ['Today: white steel road bridge, 74 m x 18 m, white box parapet girders, two slim leaning white masts',
      'with stays at the south (France) end; deck ~5.5 m above the water. From the deck the church tower',
      'rises straight ahead-left: the classic view. The 2005 white concrete arch (old photos) is gone.']),
    ('5  Station', ['sta2', 'sta1', 'staS'],
     ['Single-storey red-brick station (23 x 7 m) with a tall hipped tile roof, white trim, cross gable;',
      'separate small brick toilet house; 2 tracks, 218 m platforms, overhead catenary portals,',
      'zigzag bike shelters. Low and wide: a landmark by its roof, not its height.']),
    ('6  River front (Leiekaai, Brugstraat)', ['rf6', 'lys2', 'tor', 'leie15'],
     ['Canalised Leie 48-60 m wide, straight, with sloping riprap banks; quay ~3 m above the water at the',
      'centre. Skyline: church + the slim red-brick eclectic turret (Leiestraat 24) + brick blocks.',
      'New apartment blocks on the quay since the 2015-2020 works; moored barges.']),
    ('7  Tobacco museum & Briekenmolen', ['tab', 'mill1', 'mill2'],
     ['Museum: low modern white box with large printed panels. Next to it the whitewashed tapered tower',
      'mill on a round walled base (~3 m), black cap, pale teal sails, tail struts; ~20 m to the sail tips.',
      'Behind: a small park sloping to the high footbridge over the Leie.']),
    ('8  De Balokken', ['bal2', 'balP', 'balB', 'balA'],
     ['Nature park between the canal and the old Leie arm (the border): ponds and reeds, meadows on',
      'canal-spoil hills (up to ~8 m above the water), woods, gravel paths, a rusty steel lookout "nest".',
      'Two long high footbridges on ramps (deck 8-10 m over the water) lead in from the town.']),
]
W = 3000
COLS = 2
CELL_W = (W - 60) // COLS
PH = 300
NOTE_H = 3 * 30
TITLE_H = 44
CELL_H = TITLE_H + PH + NOTE_H + 40


def font(sz, bold=False):
    for name in (['arialbd.ttf', 'DejaVuSans-Bold.ttf'] if bold else ['arial.ttf', 'DejaVuSans.ttf']):
        try:
            return ImageFont.truetype(name, sz)
        except OSError:
            continue
    return ImageFont.load_default()


F_T, F_H, F_N, F_C, F_B = font(46, True), font(28, True), font(19), font(15), font(18, True)
credits = []
idx = {}
rows = (len(SECTIONS) + COLS - 1) // COLS
HEAD = 170
body_h = rows * CELL_H
# credits block height
n_imgs = sum(len(s[1]) for s in SECTIONS)
CRED_H = 70 + ((n_imgs + 1) // 2) * 21 + 40
H = HEAD + body_h + CRED_H
board = Image.new('RGB', (W, H), (246, 243, 236))
d = ImageDraw.Draw(board)
d.text((30, 24), 'Wervik: landmark reference board (phase A)', font=F_T, fill=(25, 25, 25))
d.text((30, 90), 'Openly licensed photos only (Wikimedia Commons, Panoramax). Numbers refer to the credits at the '
       'bottom. Key proportions are measured from GRB footprints and the DHMV II surface model (see DATA.md). '
       'For our kit: silhouettes and proportions, original signage only.', font=F_N, fill=(60, 60, 60))
d.text((30, 120), 'Panoramax views are perspective crops of 360-degree panoramas. People and plates are blurred by '
       'the source; no Google imagery was used.', font=F_N, fill=(60, 60, 60))
num = 0
for si, (title, keys, notes) in enumerate(SECTIONS):
    cx = 30 + (si % COLS) * CELL_W
    cy = HEAD + (si // COLS) * CELL_H
    d.rectangle([cx, cy, cx + CELL_W - 20, cy + CELL_H - 20], fill=(255, 255, 255), outline=(200, 195, 185))
    d.text((cx + 14, cy + 8), title, font=F_H, fill=(150, 30, 30))
    ims = []
    for k in keys:
        f = P[k]
        im = Image.open(os.path.join(f[1], f[0])).convert('RGB')
        im = im.resize((max(1, int(im.width * PH / im.height)), PH), Image.LANCZOS)
        ims.append((k, im))
    avail = CELL_W - 48 - 10 * (len(ims) - 1)
    tot = sum(im.width for _, im in ims)
    if tot > avail:
        s = avail / tot
        ims = [(k, im.resize((int(im.width * s), int(im.height * s)), Image.LANCZOS)) for k, im in ims]
    x = cx + 14
    for k, im in ims:
        y = cy + TITLE_H + (PH - im.height) // 2
        board.paste(im, (x, y))
        if k not in idx:
            num += 1
            idx[k] = num
            f = P[k]
            credits.append(dict(n=num, key=k, title=f[2], author=f[3], licence=f[4], url=f[5], file=f[0]))
        d.rectangle([x + 6, y + 6, x + 40, y + 34], fill=(20, 20, 20))
        d.text((x + 12 if idx[k] < 10 else x + 8, y + 8), str(idx[k]), font=F_B, fill=(255, 255, 255))
        x += im.width + 10
    for li, t in enumerate(notes):
        d.text((cx + 14, cy + TITLE_H + PH + 12 + li * 28), t, font=F_N, fill=(35, 35, 35))
cy = HEAD + body_h + 10
d.text((30, cy), 'Credits (author, licence, source). CC BY-SA images: the board is shared under the same licence terms '
       'where it reuses them; it is a reference sheet, not game content.', font=F_B, fill=(30, 30, 30))
for i, c in enumerate(credits):
    col, row = i % 2, i // 2
    t = f"{c['n']:>2}. {c['title'][:70]} - {c['author']} - {c['licence']}"
    d.text((30 + col * (W // 2), cy + 40 + row * 21), t, font=F_C, fill=(50, 50, 50))
board.save(OUT, quality=86, optimize=True)
json.dump(credits, open(CRED, 'w', encoding='utf-8'), indent=1, ensure_ascii=False)
print(board.size, len(credits), 'photos', os.path.getsize(OUT) // 1024, 'KB')
