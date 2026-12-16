/** Mirrors `probe::FrameAccurateSupport`. */
export type FrameAccurateSupport =
  | { readonly status: "supported" }
  | { readonly status: "unsupported"; readonly reason: string };

/** Mirrors `OpenedFile` (a flattened `probe::VideoMetadata`). Times are 0-based seconds. */
export interface VideoMetadata {
  readonly path: string;
  /**
   * When this open was requested, relative to others: higher is newer. Opens
   * can finish out of order, and only the newest one may be shown.
   */
  readonly openId: number;
  /** Addresses this file on the loopback preview server; random and URL-safe. */
  readonly previewToken: string;
  /** Origin of the server streaming the file; append `/{previewToken}`. */
  readonly previewBaseUrl: string;
  readonly duration: number;
  readonly startTime: number;
  readonly width: number;
  readonly height: number;
  readonly videoCodec: string;
  readonly audioCodec: string | null;
  readonly container: string;
  readonly sizeBytes: number;
  readonly frameRate: number | null;
  readonly hasBFrames: boolean;
  /** Whether a frame-accurate export can handle this file, and if not, why. */
  readonly frameAccurate: FrameAccurateSupport;
}

/** Mirrors `ToolStatus`. A `null` version means the tool is not on `$PATH`. */
export interface ToolStatus {
  readonly ffmpeg: string | null;
  readonly ffprobe: string | null;
}

/** Mirrors `trim::ExportReport`. */
export interface ExportReport {
  readonly destPath: string;
  readonly requestedDuration: number;
  readonly actualDuration: number;
  readonly sizeBytes: number;
}

/** Mirrors the `AppError` serialisation. */
export interface AppErrorPayload {
  readonly kind:
    | "toolMissing"
    | "toolFailed"
    | "unparsable"
    | "io"
    | "invalid";
  readonly message: string;
}

export interface KeyframeBatchEvent {
  readonly scanId: number;
  readonly times: readonly number[];
}

export interface KeyframeDoneEvent {
  readonly scanId: number;
  readonly total: number;
  readonly cancelled: boolean;
  readonly error: string | null;
}
