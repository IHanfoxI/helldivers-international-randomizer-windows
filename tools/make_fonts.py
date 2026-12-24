"""Regenera assets/fonts/ desde Google Fonts: instancia los pesos que usa la
interfaz y recorta cada fuente a los caracteres de assets/i18n.json (las CJK
enteras pesan 38 MB). Correr después de tocar los textos.

    pip install fonttools brotli
    python tools/make_fonts.py
"""
import json, os, tempfile, urllib.request
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OUT = os.path.join(ROOT, "assets", "fonts")
BASE = "https://raw.githubusercontent.com/google/fonts/main/ofl/"
LATIN = "".join(map(chr, [*range(0x20, 0x250), *range(0x400, 0x460), *range(0x2010, 0x2027), 0x20AC]))

strings = json.load(open(os.path.join(ROOT, "assets", "i18n.json"), encoding="utf-8"))


def chars(*langs):
    """Lo que se puede ver en esos idiomas, más los nombres nativos de todos."""
    return ("".join(json.dumps(strings[l], ensure_ascii=False) for l in langs)
            + "".join(s["endonym"] for s in strings.values()))


FONTS = [
    ("sofiasansextracondensed/SofiaSansExtraCondensed", 850, "display.ttf", LATIN),
    ("sofiasanssemicondensed/SofiaSansSemiCondensed", 550, "text.ttf", LATIN),
    ("notosansjp/NotoSansJP", 600, "jp.ttf", chars("jp")),
    ("notosanssc/NotoSansSC", 600, "cn.ttf", chars("cn")),
    ("notosanskr/NotoSansKR", 600, "ko.ttf", chars("ko")),
]


def russian_forms(font):
    """Sofia Sans trae por defecto las formas búlgaras del cirílico y deja las
    rusas para `locl`, que egui no aplica: se ponen directo en el cmap."""
    gsub = font["GSUB"].table
    swap = {}
    for script in gsub.ScriptList.ScriptRecord:
        for lang in script.Script.LangSysRecord:
            if script.ScriptTag != "cyrl" or lang.LangSysTag.strip() != "RUS":
                continue
            for i in lang.LangSys.FeatureIndex:
                feature = gsub.FeatureList.FeatureRecord[i]
                if feature.FeatureTag == "locl":
                    for n in feature.Feature.LookupListIndex:
                        for sub in gsub.LookupList.Lookup[n].SubTable:
                            swap.update(getattr(sub, "ExtSubTable", sub).mapping)
    assert swap
    for table in font["cmap"].tables:
        for code, glyph in table.cmap.items():
            table.cmap[code] = swap.get(glyph, glyph)


for path, weight, name, text in FONTS:
    with tempfile.TemporaryDirectory() as tmp:
        src = os.path.join(tmp, "f.ttf")
        urllib.request.urlretrieve(BASE + path + "%5Bwght%5D.ttf", src)
        font = TTFont(src)
        if text is LATIN:
            russian_forms(font)
        # recortar antes de instanciar: con las CJK es mucho más rápido
        opts = subset.Options(layout_features=["kern", "liga", "mark"], hinting=False)
        s = subset.Subsetter(opts)
        s.populate(text=text)
        s.subset(font)
        font = instancer.instantiateVariableFont(font, {"wght": weight})
        font.save(os.path.join(OUT, name))
        print(name, os.path.getsize(os.path.join(OUT, name)) // 1024, "KB")
