/** 写真選択の検査に使う、左が赤、右が青の合成 PNG を作る。実際の写真は使わない。 */
import { crc32, deflateSync } from "node:zlib";

/** 長さ、種類、中身、検査値を PNG の一区切りにまとめる。 */
function chunk(type: string, data: Buffer): Buffer {
	const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
	const head = Buffer.alloc(4);
	const tail = Buffer.alloc(4);

	head.writeUInt32BE(data.length);
	tail.writeUInt32BE(crc32(body));

	return Buffer.concat([head, body, tail]);
}

/** 指定した大きさの RGB 画像を返す。 */
export function picture(width: number, height: number): Buffer {
	const header = Buffer.alloc(13);
	const row = Buffer.alloc(1 + width * 3);

	header.writeUInt32BE(width, 0);
	header.writeUInt32BE(height, 4);
	header.set([8, 2, 0, 0, 0], 8);

	for (let x = 0; x < width; x++) {
		const color = x < width / 2 ? [214, 48, 49] : [9, 90, 214];

		row.set(color, 1 + x * 3);
	}

	const pixels = Buffer.concat(Array.from({ length: height }, () => row));

	return Buffer.concat([
		Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
		chunk("IHDR", header),
		chunk("IDAT", deflateSync(pixels)),
		chunk("IEND", Buffer.alloc(0)),
	]);
}
