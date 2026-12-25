// 写真ライブラリへの保存と、OS の写真選択画面。
import Photos
import PhotosUI
import UIKit
import UniformTypeIdentifiers

/// 一度に返す画像の合計の上限。結果は 4 MiB の JSON に収める。
private let photoBytes = 2_800_000

/// 画像を長辺 limit 以下に縮め、JPEG にする。
private func shrink(_ image: UIImage, limit: CGFloat, quality: CGFloat) -> Data? {
	let longest = max(image.size.width, image.size.height)
	let scale = longest > limit ? limit / longest : 1
	let size = CGSize(width: (image.size.width * scale).rounded(), height: (image.size.height * scale).rounded())
	let format = UIGraphicsImageRendererFormat.default()

	format.scale = 1
	let resized = UIGraphicsImageRenderer(size: size, format: format).image { _ in
		image.draw(in: CGRect(origin: .zero, size: size))
	}

	return resized.jpegData(compressionQuality: quality)
}

final class PhotosModule: NSObject, NativeModule, PHPickerViewControllerDelegate {
	let name = "photos"
	/// 選択画面の返事と指定。同時に一つだけ。
	private var picking: (reply: Reply, limit: CGFloat, quality: CGFloat)?

	func call(_ method: String, _ args: Args, _ reply: Reply) {
		let level: PHAccessLevel = args.string("access") == "addOnly" ? .addOnly : .readWrite

		switch method {
		case "status":
			reply.ok(permission(PHPhotoLibrary.authorizationStatus(for: level).rawValue))
		case "requestAccess":
			PHPhotoLibrary.requestAuthorization(for: level) { status in
				reply.ok(permission(status.rawValue))
			}
		case "save":
			save(args, reply)
		case "pick":
			pick(args, reply)
		default:
			reply.fail(.invalid)
		}
	}

	/// base64 の画像か動画を写真ライブラリに加える。追加だけの許可で足りる。
	private func save(_ args: Args, _ reply: Reply) {
		guard let encoded = args.string("data"), let data = Data(base64Encoded: encoded) else {
			return reply.fail(.invalid)
		}

		let video = args.string("kind") == "video"
		var file: URL?

		if video {
			let name = (args.string("extension") ?? "mp4").filter { $0.isLetter || $0.isNumber }
			let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + "." + name)

			guard (try? data.write(to: url)) != nil else {
				return reply.fail(.io)
			}

			file = url
		} else if UIImage(data: data) == nil {
			return reply.fail(.invalid)
		}

		var created: String?

		PHPhotoLibrary.shared().performChanges({
			let request = PHAssetCreationRequest.forAsset()

			if let file = file {
				request.addResource(with: .video, fileURL: file, options: nil)
			} else {
				request.addResource(with: .photo, data: data, options: nil)
			}

			created = request.placeholderForCreatedAsset?.localIdentifier
		}) { success, error in
			if let file = file {
				try? FileManager.default.removeItem(at: file)
			}

			if success {
				reply.ok(["id": created.map { $0 as Any } ?? NSNull()])
			} else {
				let denied = (error as NSError?)?.domain == PHPhotosErrorDomain && (error as NSError?)?.code == PHPhotosError.accessUserDenied.rawValue

				reply.fail(denied ? .denied : .io)
			}
		}
	}

	/// OS の選択画面を開く。この画面は写真の許可なしで使え、選んだものだけが渡る。
	private func pick(_ args: Args, _ reply: Reply) {
		let limit = CGFloat(min(max(args.double("maxDimension") ?? 2048, 64), 4096))
		let quality = CGFloat(min(max(args.double("quality") ?? 0.85, 0.1), 1))
		let count = min(max(args.int("limit") ?? 1, 0), 10)

		DispatchQueue.main.async {
			guard self.picking == nil, let presenter = Bridge.presenter() else {
				return reply.fail(.busy)
			}

			var configuration = PHPickerConfiguration()

			configuration.filter = .images
			configuration.selectionLimit = count
			let picker = PHPickerViewController(configuration: configuration)

			picker.delegate = self
			self.picking = (reply, limit, quality)
			reply.onCancel = { [weak self, weak picker] in
				DispatchQueue.main.async {
					picker?.dismiss(animated: true)
					self?.picking = nil
				}
			}
			presenter.present(picker, animated: true)
		}
	}

	func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
		picker.dismiss(animated: true)

		guard let (reply, limit, quality) = picking else {
			return
		}

		picking = nil

		if results.isEmpty {
			return reply.fail(.cancelled)
		}

		let group = DispatchGroup()
		let lock = NSLock()
		var images: [Int: [String: Any]] = [:]

		for (index, result) in results.enumerated() {
			group.enter()
			result.itemProvider.loadObject(ofClass: UIImage.self) { object, _ in
				defer { group.leave() }

				guard let image = object as? UIImage, let data = shrink(image, limit: limit, quality: quality) else {
					return
				}

				let item: [String: Any] = [
					"name": result.itemProvider.suggestedName ?? "image",
					"type": "image/jpeg",
					"originalWidth": Int(image.size.width), "originalHeight": Int(image.size.height),
					"data": data.base64EncodedString(),
				]

				lock.lock()
				images[index] = item
				lock.unlock()
			}
		}

		group.notify(queue: .global(qos: .userInitiated)) {
			let ordered = images.keys.sorted().compactMap { images[$0] }
			let total = ordered.reduce(0) { $0 + (($1["data"] as? String)?.utf8.count ?? 0) }

			if total > photoBytes * 4 / 3 {
				return reply.fail(.tooLarge)
			}

			reply.ok(ordered)
		}
	}
}
