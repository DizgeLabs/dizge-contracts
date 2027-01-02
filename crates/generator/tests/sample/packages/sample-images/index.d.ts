// Generated from contracts/sample-images. Do not edit.

/** Has folders of its own. */
export interface Folder {
    name: string;
    folders: Folder[];
    imageIds: string[] | null;
}

export interface CreateImageRequest {
    name: ImageName;
    media: Media;
    metadata?: Metadata;
}

/** Something that is not saved yet. */
export interface Draft<T> {
    content: T;
    earlier?: T[] | null;
    preview: ImageSize;
}

/** An image and what became of it.
 * Its sizes are at `/images/*\/sizes`. */
export interface ImageDto {
    imageId: string;
    name: ImageName;
    caption?: string | null;
    status: ImageStatus;
    uploadedAt: string;
    startedAt: string | null;
    finishedAt: string | null;
    error: ImageError | null;
    folderId: string | null;
    folderName: string | null;
    /** The place in its folder. */
    position?: number;
    sizes: ImageSize[];
    tags: Tags | null;
}

export type ImageStatus =
    /** Waits for its turn. */
    | "queued"
    /** Waits until somebody continues it. */
    | "paused"
    | "resizing"
    | "done"
    /** The `error` says why. */
    | "failed";

export type ImageError =
    | "too-large"
    | "unreadable"
    | "timeout";

/** A tag, or a list of filters. */
export type ImageFilter = unknown;

export interface FilterByTag {
    tag: Tag;
}

export interface ImageSize {
    width: Pixels;
    height: Pixels;
    scale: number;
    format: ImageSizeFormat;
    public: boolean;
    colors?: string[];
}

export type ImageSizeFormat =
    | "png"
    | "webp";

export interface ListImagesQuery {
    status?: ImageStatus;
    cursor?: string;
    page?: number;
    before?: string | null;
}

/** What the camera wrote. Every camera has fields of its own. */
export interface Metadata {
    camera: string;
    lens?: { [key: string]: unknown };
    raw: unknown;
    /** The fields that the contract does not name. */
    [key: string]: unknown;
}

/** Names that a language keeps for itself or cannot write. */
export interface OddNames {
    type: string;
    self: OddNamesSelf;
    "2x": boolean;
    "x-image.id"?: string;
    imageURL: string;
    constructor: unknown;
}

export type OddNamesSelf =
    | "self"
    | "2"
    | "low-light";

export interface PreviewRequest {
    kind: PreviewRequestKind;
    media: Media | null;
    size?: ImageSize;
}

export type PreviewRequestKind =
    | "photo"
    | "drawing"
    | "any"
    | "none";

export interface ResizeAttempt {
    error: ImageError | null;
    retryAt: string | null;
}

/** What a search found. */
export interface SearchAnswer<T> {
    best: T | null;
    others: T[];
    total: number;
}

export interface SearchImagesRequest {
    search: import("dizge-contracts-sample-text-search").SearchRequest;
    without?: import("dizge-contracts-sample-text-search").SearchText[];
    filter?: ImageFilter | null;
}

/** An absent field stays as it is, a null empties it. */
export interface UpdateImageRequest {
    name?: ImageName;
    caption?: string | null;
    tags?: Tags | null;
}

export type Drawing =
    | Sketch
    | Painting;

/** Has nothing but its tag. */
export interface Sketch {
    type: "sketch";
}

export interface Painting {
    type: "painting";
    colors: string[];
    /** The fields that the contract does not name. */
    [key: string]: unknown;
}

/** The only one without a tag. */
export interface Link {
    url: string;
}

/** Whatever becomes an image. */
export type Media =
    | Photo
    | Drawing
    | Link;

export interface Photo {
    type: "photo";
    width: Pixels;
    metadata?: Metadata | null;
}

export interface ImagePlace {
    folderId: string | null;
    position?: number;
}

export type ImageSource =
    | UploadedFile
    | WebAddress;

export interface UploadedFile {
    type: "file";
    fileName: string;
}

export interface WebAddress {
    type: "web";
    url: string;
}

/** An image, and the one it was made from. */
export interface ImageVersion {
    imageId: string;
    madeFrom: ImageVersion | null;
}

export interface RenameImageRequest {
    name: ImageName;
    note?: string | null;
}

export type ImageName = string;

export interface ResizeJob {
    status: ResizeJobStatus;
    finishedAt: string | null;
    error: string | null;
}

export type ResizeJobStatus =
    | "queued"
    | "done"
    | "failed";

export type Pixels = number;

export type Tag = string;

export type Tags = Tag[];

export interface ImageResizedData {
    imageId: string;
    sizes: ImageSize[];
}

// Each returns the value, or throws an error that names every problem.
export function readFolder(value: unknown): Folder;
export function readCreateImageRequest(value: unknown): CreateImageRequest;
export function readDraft(value: unknown): Draft<unknown>;
export function readImageDto(value: unknown): ImageDto;
export function readImageStatus(value: unknown): ImageStatus;
export function readImageError(value: unknown): ImageError;
export function readImageFilter(value: unknown): ImageFilter;
export function readFilterByTag(value: unknown): FilterByTag;
export function readImageSize(value: unknown): ImageSize;
export function readListImagesQuery(value: unknown): ListImagesQuery;
export function readMetadata(value: unknown): Metadata;
export function readOddNames(value: unknown): OddNames;
export function readPreviewRequest(value: unknown): PreviewRequest;
export function readResizeAttempt(value: unknown): ResizeAttempt;
export function readSearchAnswer(value: unknown): SearchAnswer<unknown>;
export function readSearchImagesRequest(value: unknown): SearchImagesRequest;
export function readUpdateImageRequest(value: unknown): UpdateImageRequest;
export function readDrawing(value: unknown): Drawing;
export function readSketch(value: unknown): Sketch;
export function readPainting(value: unknown): Painting;
export function readLink(value: unknown): Link;
export function readMedia(value: unknown): Media;
export function readPhoto(value: unknown): Photo;
export function readImagePlace(value: unknown): ImagePlace;
export function readImageSource(value: unknown): ImageSource;
export function readUploadedFile(value: unknown): UploadedFile;
export function readWebAddress(value: unknown): WebAddress;
export function readImageVersion(value: unknown): ImageVersion;
export function readRenameImageRequest(value: unknown): RenameImageRequest;
export function readImageName(value: unknown): ImageName;
export function readResizeJob(value: unknown): ResizeJob;
export function readPixels(value: unknown): Pixels;
export function readTag(value: unknown): Tag;
export function readTags(value: unknown): Tags;
export function readImageResizedData(value: unknown): ImageResizedData;

/** The HTTP API. A `path` starts at the base URL of the service. */
export const operations: {
    /** `returns: list of Folder` */
    listFolders: { method: "GET", path: "/folders" },
    /** `query: ListImagesQuery`, `returns: page of ImageDto` */
    listImages: { method: "GET", path: "/images" },
    /** `body: CreateImageRequest`, `returns: ImageDto` */
    createImage: { method: "POST", path: "/images" },
    /** `returns: ImageDto` */
    getImage: { method: "GET", path: "/images/{imageId}" },
    /** Leaves the sizes as they are.
     *
     * `body: UpdateImageRequest`, `returns: ImageDto` */
    updateImage: { method: "PATCH", path: "/images/{imageId}" },
    /** `returns: ImageDto` */
    deleteImage: { method: "DELETE", path: "/images/{imageId}" },
    /** `body: Metadata`, `returns: Metadata` */
    replaceMetadata: { method: "PUT", path: "/images/{imageId}/metadata" },
    /** `query: ListImagesQuery`, `body: SearchImagesRequest`, `returns: cursor of ImageDto` */
    searchImages: { method: "POST", path: "/images/search" },
};

/** Reads the `data` of an event, by the `type` of the event. */
export const events: {
    /** Every size is ready. */
    "images.image.resized": (data: unknown) => ImageResizedData,
    "images.photo.added": (data: unknown) => Photo,
    "images.names.changed": (data: unknown) => OddNames,
};

/** The HTTP status of each error code. */
export const errors: {
    /** No image has this id. */
    IMAGE_NOT_FOUND: 404,
    FOLDER_NOT_FOUND: 404,
    IMAGE_NAME_TAKEN: 409,
    FOLDER_NOT_EMPTY: 409,
};

/** The name of each HTTP header. */
export const headers: {
    /** The same for every try of one request, so that the service carries it out only once.
     *
     * `type: uuid` */
    IDEMPOTENCY_KEY: "idempotency-key",
    /** `type: integer` */
    X_IMAGES_LEFT: "x-images-left",
};

/** The JSON Schema of this contract and of each one it uses, by file name. */
export const schemas: { [file: string]: object };
