# Paints installer/window.png, the one picture the installer's window shows (slimehedron.iss), out of the site's own art.
# python vst/installer/window.py      (needs pillow, fonttools, brotli)
import io, os
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'); W, H = 1200, 860
art = lambda n: Image.open(os.path.join(R, n)).convert('RGBA')
def font(px):
    f = TTFont(os.path.join(R, 'fonts/quicksand-latin.woff2')); f = instantiateVariableFont(f, {'wght': 700}) if 'fvar' in f else f
    f.flavor = None; b = io.BytesIO(); f.save(b); b.seek(0); return ImageFont.truetype(b, px)
bg = art('bg-desktop.jpg'); k = H / (bg.height - 14); bg = bg.resize((round(bg.width * k), round(bg.height * k)), Image.LANCZOS)
im = bg.crop((160, 8, 160 + W, 8 + H))
card = Image.new('RGBA', (W, H)); ImageDraw.Draw(card).rounded_rectangle((500, 70, 1140, 640), 56, fill=(255, 255, 255, 255))
shade = Image.new('RGBA', (W, H)); ImageDraw.Draw(shade).rounded_rectangle((500, 84, 1140, 654), 56, fill=(20, 90, 70, 90)); im.alpha_composite(shade.filter(ImageFilter.GaussianBlur(18))); im.alpha_composite(card)
def put(n, w, x, foot):
    a = art(n); a = a.crop(a.getbbox()); a = a.resize((w, round(a.height * w / a.width)), Image.LANCZOS); im.alpha_composite(a, (x, foot - a.height))
put('slimelogo.png', 400, 50, 600)
for n, w, x, y in (('minis/pink1.png', 150, 60, 800), ('minis/teal.png', 170, 290, 815), ('minis/violet.png', 150, 540, 800), ('minis/bo.png', 170, 760, 815), ('minis/orange.png', 150, 1000, 800)): put(n, w, x, y)
ImageDraw.Draw(im).text((820, 150), 'Slimehedron', font=font(88), fill=(38, 70, 83), anchor='mm')
im.convert('RGB').save(os.path.join(R, 'vst/installer/window.png'), optimize=True)
