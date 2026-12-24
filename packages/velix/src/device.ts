// velix/device の公開名を一か所にまとめる。処理や副作用は実装モジュールで管理する。
export { AppState, OS, Platform, SystemTheme, Keyboard } from "velix/environment";
export type { AppStatus, PlatformChoices, PlatformName, SystemColorScheme } from "velix/environment";
export { DeviceError } from "velix/operation";
export type { DeviceTask, DeviceErrorCode } from "velix/operation";
export { Location } from "velix/location";
export type { LocationPermission, LocationService, Position } from "velix/location-data";
export { Network } from "velix/network";
export type {
	NetworkMethod, NetworkOptions, NetworkResponse, NetworkService,
} from "velix/network-data";
export { SecureStorage } from "velix/secrets";
export type { SecretService } from "velix/secret-data";
export { Biometrics } from "velix/biometrics";
export type { BiometricService } from "velix/biometric-data";
export { FilePicker } from "velix/file-picker";
export type { FilePickerService, PickedFile, PickKind } from "velix/file-picker-data";
export { Share } from "velix/share";
export type { ShareContent, ShareService } from "velix/share-data";
export { Audio } from "velix/audio";
export type { AudioOptions, AudioPlayer } from "velix/audio";
export type { MediaStatus } from "velix/media";
export { Camera } from "velix/camera";
export type { CameraService, Photo } from "velix/camera";
export { Clipboard } from "velix/clipboard";
export { Haptics } from "velix/haptics";
export type { ImpactStyle, NotificationStyle } from "velix/haptics";
export { MenuBar } from "velix/menu";
export type { Menu, MenuItem } from "velix/menu";
export { Window } from "velix/window";
export type { WindowOptions } from "velix/window";
export { Screen } from "velix/screen";
export type { ScreenOptions, ScreenOrientation, StatusBarContent } from "velix/screen";
export { FileSystem, createMemoryFileSystem } from "velix/files";
export type { TextFileSystem, WriteOptions } from "velix/files";
