"""画像比較だけに使う小さなフォントを作る。外部のフォントの字形は使わない。

使い方: pip install fonttools==4.69.1 && python3 make_font.py
"""

from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen


def polygon(pen, points):
	"""直線だけの輪郭を加える。"""
	pen.moveTo(points[0])
	for point in points[1:]:
		pen.lineTo(point)
	pen.closePath()


def ellipse(pen, box, reverse):
	"""2次曲線4本の輪郭を加える。逆向きにすると穴になる。"""
	left, bottom, right, top = box
	x, y = (left + right) // 2, (bottom + top) // 2
	curves = [
		((right, top), (right, y)), ((right, bottom), (x, bottom)),
		((left, bottom), (left, y)), ((left, top), (x, top)),
	]
	if reverse:
		curves = [
			((left, top), (left, y)), ((left, bottom), (x, bottom)),
			((right, bottom), (right, y)), ((right, top), (x, top)),
		]
	pen.moveTo((x, top))
	for control, end in curves:
		pen.qCurveTo(control, end)
	pen.closePath()


def glyphs():
	"""空白、直線、曲線、斜線の字形を返す。"""
	pens = {name: TTGlyphPen(None) for name in [".notdef", "H", "O", "A"]}
	polygon(pens["H"], [
		(80, 0), (80, 700), (180, 700), (180, 400), (420, 400), (420, 700),
		(520, 700), (520, 0), (420, 0), (420, 310), (180, 310), (180, 0),
	])
	ellipse(pens["O"], (40, -10, 560, 710), False)
	ellipse(pens["O"], (140, 90, 460, 610), True)
	polygon(pens["A"], [(20, 0), (250, 700), (350, 700), (580, 0), (470, 0), (300, 560), (130, 0)])
	return {name: pen.glyph() for name, pen in pens.items()}


def main():
	"""同じ入力から同じファイルを書き出す。"""
	order = [".notdef", "H", "O", "A"]
	font = FontBuilder(1000, isTTF=True)
	font.setupGlyphOrder(order)
	font.setupCharacterMap({ord(name): name for name in order[1:]})
	font.setupGlyf(glyphs())
	font.setupHorizontalMetrics({name: (600, 0) for name in order})
	font.setupHorizontalHeader(ascent=800, descent=-200)
	font.setupNameTable({"familyName": "Velix Test", "styleName": "Regular"})
	font.setupOS2(sTypoAscender=800, sTypoDescender=-200, usWinAscent=800, usWinDescent=200)
	font.setupPost()
	font.updateHead(created=0, modified=0)
	font.font.recalcTimestamp = False
	font.save(Path(__file__).with_name("velix-test.ttf"))


main()
