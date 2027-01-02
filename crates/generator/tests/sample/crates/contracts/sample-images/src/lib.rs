// Generated from contracts/sample-images. Do not edit.

//! Made up for the tests and the pages in `docs`. It has every part of the notation.

#![allow(clippy::all, clippy::pedantic, rustdoc::all)]

mod read;

pub use dizge_contract_types::Checked;
pub use read::schemas;

/// Has folders of its own.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Folder {
    pub name: String,
    pub folders: Vec<Folder>,
    #[serde(rename = "imageIds")]
    pub image_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CreateImageRequest {
    pub name: ImageName,
    pub media: Media,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Something that is not saved yet.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Draft<T> {
    pub content: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earlier: Option<Option<Vec<T>>>,
    pub preview: ImageSize,
}

/// An image and what became of it.
/// Its sizes are at `/images/*/sizes`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImageDto {
    #[serde(rename = "imageId")]
    pub image_id: String,
    pub name: ImageName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<Option<String>>,
    pub status: ImageStatus,
    #[serde(rename = "uploadedAt")]
    pub uploaded_at: String,
    #[serde(rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(rename = "finishedAt")]
    pub finished_at: Option<String>,
    pub error: Option<ImageError>,
    #[serde(rename = "folderId")]
    pub folder_id: Option<String>,
    #[serde(rename = "folderName")]
    pub folder_name: Option<String>,
    /// The place in its folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
    pub sizes: Vec<ImageSize>,
    pub tags: Option<Tags>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum ImageStatus {
    /// Waits for its turn.
    #[serde(rename = "queued")]
    Queued,
    /// Waits until somebody continues it.
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "resizing")]
    Resizing,
    #[serde(rename = "done")]
    Done,
    /// The `error` says why.
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum ImageError {
    #[serde(rename = "too-large")]
    TooLarge,
    #[serde(rename = "unreadable")]
    Unreadable,
    #[serde(rename = "timeout")]
    Timeout,
}

/// A tag, or a list of filters.
pub type ImageFilter = serde_json::Value;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct FilterByTag {
    pub tag: Tag,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImageSize {
    pub width: Pixels,
    pub height: Pixels,
    pub scale: f64,
    pub format: ImageSizeFormat,
    pub public: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum ImageSizeFormat {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ListImagesQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ImageStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Option<String>>,
}

/// What the camera wrote. Every camera has fields of its own.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Metadata {
    pub camera: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens: Option<serde_json::Map<String, serde_json::Value>>,
    pub raw: serde_json::Value,
    /// The fields that the contract does not name.
    #[serde(flatten, serialize_with = "read::rest_of_Metadata")]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

/// Names that a language keeps for itself or cannot write.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct OddNames {
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(rename = "self")]
    pub self_: OddNamesSelf,
    #[serde(rename = "2x")]
    pub _2x: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "x-image.id")]
    pub x_image_id: Option<String>,
    #[serde(rename = "imageURL")]
    pub image_url: String,
    pub constructor: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum OddNamesSelf {
    #[serde(rename = "self")]
    Self_,
    #[serde(rename = "2")]
    _2,
    #[serde(rename = "low-light")]
    LowLight,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct PreviewRequest {
    pub kind: PreviewRequestKind,
    pub media: Option<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<ImageSize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum PreviewRequestKind {
    #[serde(rename = "photo")]
    Photo,
    #[serde(rename = "drawing")]
    Drawing,
    #[serde(rename = "any")]
    Any,
    #[serde(rename = "none")]
    None,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ResizeAttempt {
    pub error: Option<ImageError>,
    #[serde(rename = "retryAt")]
    pub retry_at: Option<String>,
}

/// What a search found.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SearchAnswer<T> {
    pub best: Option<T>,
    pub others: Vec<T>,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SearchImagesRequest {
    pub search: dizge_contracts_sample_text_search::SearchRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without: Option<Vec<dizge_contracts_sample_text_search::SearchText>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Option<ImageFilter>>,
}

/// An absent field stays as it is, a null empties it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct UpdateImageRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<ImageName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Option<Tags>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum Drawing {
    Sketch(Sketch),
    Painting(Painting),
}

/// Has nothing but its tag.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename = "sketch")]
pub struct Sketch {}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename = "painting")]
pub struct Painting {
    pub colors: Vec<String>,
    /// The fields that the contract does not name.
    #[serde(flatten, serialize_with = "read::rest_of_Painting")]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

/// The only one without a tag.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Link {
    pub url: String,
}

/// Whatever becomes an image.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum Media {
    Photo(Photo),
    Drawing(Drawing),
    Link(Link),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename = "photo")]
pub struct Photo {
    pub width: Pixels,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Option<Metadata>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImagePlace {
    #[serde(rename = "folderId")]
    pub folder_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum ImageSource {
    UploadedFile(UploadedFile),
    WebAddress(WebAddress),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename = "file")]
pub struct UploadedFile {
    #[serde(rename = "fileName")]
    pub file_name: String,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename = "web")]
pub struct WebAddress {
    pub url: String,
}

/// An image, and the one it was made from.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImageVersion {
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(rename = "madeFrom")]
    pub made_from: Option<Box<ImageVersion>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct RenameImageRequest {
    pub name: ImageName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Option<String>>,
}

pub type ImageName = String;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ResizeJob {
    pub status: ResizeJobStatus,
    #[serde(rename = "finishedAt")]
    pub finished_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum ResizeJobStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "failed")]
    Failed,
}

pub type Pixels = i64;

pub type Tag = String;

pub type Tags = Vec<Tag>;

/// Every size is ready.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImageResizedData {
    #[serde(rename = "imageId")]
    pub image_id: String,
    pub sizes: Vec<ImageSize>,
}

impl ImageResizedData {
    /// The `type` of the event.
    pub const TYPE: &'static str = "images.image.resized";

    /// What the event is about.
    pub fn subject(&self) -> &str {
        &self.image_id
    }
}

impl Photo {
    /// The `type` of the event.
    pub const TYPE: &'static str = "images.photo.added";
}

impl OddNames {
    /// The `type` of the event.
    pub const TYPE: &'static str = "images.names.changed";

    /// What the event is about.
    pub fn subject(&self) -> &str {
        &self.type_
    }
}

pub mod operations {
    pub use dizge_contract_types::Operation;

    /// `returns: list of Folder`
    pub const LIST_FOLDERS: Operation = Operation {
        method: "GET",
        path: "/folders",
    };

    /// `query: ListImagesQuery`, `returns: page of ImageDto`
    pub const LIST_IMAGES: Operation = Operation {
        method: "GET",
        path: "/images",
    };

    /// `body: CreateImageRequest`, `returns: ImageDto`
    pub const CREATE_IMAGE: Operation = Operation {
        method: "POST",
        path: "/images",
    };

    /// `returns: ImageDto`
    pub const GET_IMAGE: Operation = Operation {
        method: "GET",
        path: "/images/{imageId}",
    };

    /// Leaves the sizes as they are.
    ///
    /// `body: UpdateImageRequest`, `returns: ImageDto`
    pub const UPDATE_IMAGE: Operation = Operation {
        method: "PATCH",
        path: "/images/{imageId}",
    };

    /// `returns: ImageDto`
    pub const DELETE_IMAGE: Operation = Operation {
        method: "DELETE",
        path: "/images/{imageId}",
    };

    /// `body: Metadata`, `returns: Metadata`
    pub const REPLACE_METADATA: Operation = Operation {
        method: "PUT",
        path: "/images/{imageId}/metadata",
    };

    /// `query: ListImagesQuery`, `body: SearchImagesRequest`, `returns: cursor of ImageDto`
    pub const SEARCH_IMAGES: Operation = Operation {
        method: "POST",
        path: "/images/search",
    };
}

pub mod errors {
    pub use dizge_contract_types::ErrorCode;

    /// No image has this id.
    pub const IMAGE_NOT_FOUND: ErrorCode = ErrorCode {
        code: "IMAGE_NOT_FOUND",
        status: 404,
    };

    pub const FOLDER_NOT_FOUND: ErrorCode = ErrorCode {
        code: "FOLDER_NOT_FOUND",
        status: 404,
    };

    pub const IMAGE_NAME_TAKEN: ErrorCode = ErrorCode {
        code: "IMAGE_NAME_TAKEN",
        status: 409,
    };

    pub const FOLDER_NOT_EMPTY: ErrorCode = ErrorCode {
        code: "FOLDER_NOT_EMPTY",
        status: 409,
    };
}

pub mod headers {
    /// The same for every try of one request, so that the service carries it out only once.
    ///
    /// `type: uuid`
    pub const IDEMPOTENCY_KEY: &str = "idempotency-key";

    /// `type: integer`
    pub const X_IMAGES_LEFT: &str = "x-images-left";
}
