// Generated from contracts/sample-images. Do not edit.

import { Ajv2020 } from "ajv/dist/2020.js";
import { schemas as dizge_contracts_sample_text_search } from "dizge-contracts-sample-text-search";
import schema from "./schema.js";

const FILE = "sample-images.json";
export const schemas = { ...dizge_contracts_sample_text_search, [FILE]: schema };

const ajv = new Ajv2020({
    allErrors: true,
    // Every object of JavaScript has a `constructor`, also when the JSON has none.
    ownProperties: true,
    strictTypes: false,
    verbose: true,
});
for (const [file, schema] of Object.entries(schemas)) {
    ajv.addSchema(schema, file);
}

function reader(name) {
    let validate;
    return (value) => {
        validate ??= ajv.compile({ $ref: `${FILE}#/$defs/${name}` });
        if (validate(value)) {
            return value;
        }
        // "if" only repeats that the schema in its "then" or "else" was broken.
        const errors = validate.errors.filter(({ keyword }) => keyword !== "if");
        throw new Error(errors.map(problem).join("\n"));
    };
}

function problem({ instancePath, keyword, message, params, parentSchema }) {
    if (keyword === "false schema") {
        // The rule `absent` of a `when` table. ajv says "boolean schema is false".
        return `${instancePath}: must be absent`;
    }
    // A missing field has no value to look at, so its schema says what is allowed.
    const missing = parentSchema.properties?.[params.missingProperty];
    const values = params.allowedValues ?? missing?.enum;
    const value = params.additionalProperty ?? params.allowedValue ?? missing?.const;
    const detail = values?.join(", ") ?? value;
    return `${instancePath || "/"}: ${message}${detail ? `: ${detail}` : ""}`;
}

export const readFolder = reader("Folder");
export const readCreateImageRequest = reader("CreateImageRequest");
export const readDraft = reader("Draft");
export const readImageDto = reader("ImageDto");
export const readImageStatus = reader("ImageStatus");
export const readImageError = reader("ImageError");
export const readImageFilter = reader("ImageFilter");
export const readFilterByTag = reader("FilterByTag");
export const readImageSize = reader("ImageSize");
export const readListImagesQuery = reader("ListImagesQuery");
export const readMetadata = reader("Metadata");
export const readOddNames = reader("OddNames");
export const readPreviewRequest = reader("PreviewRequest");
export const readResizeAttempt = reader("ResizeAttempt");
export const readSearchAnswer = reader("SearchAnswer");
export const readSearchImagesRequest = reader("SearchImagesRequest");
export const readUpdateImageRequest = reader("UpdateImageRequest");
export const readDrawing = reader("Drawing");
export const readSketch = reader("Sketch");
export const readPainting = reader("Painting");
export const readLink = reader("Link");
export const readMedia = reader("Media");
export const readPhoto = reader("Photo");
export const readImagePlace = reader("ImagePlace");
export const readImageSource = reader("ImageSource");
export const readUploadedFile = reader("UploadedFile");
export const readWebAddress = reader("WebAddress");
export const readImageVersion = reader("ImageVersion");
export const readRenameImageRequest = reader("RenameImageRequest");
export const readImageName = reader("ImageName");
export const readResizeJob = reader("ResizeJob");
export const readPixels = reader("Pixels");
export const readTag = reader("Tag");
export const readTags = reader("Tags");
export const readImageResizedData = reader("ImageResizedData");

export const operations = {
    listFolders: { method: "GET", path: "/folders" },
    listImages: { method: "GET", path: "/images" },
    createImage: { method: "POST", path: "/images" },
    getImage: { method: "GET", path: "/images/{imageId}" },
    updateImage: { method: "PATCH", path: "/images/{imageId}" },
    deleteImage: { method: "DELETE", path: "/images/{imageId}" },
    replaceMetadata: { method: "PUT", path: "/images/{imageId}/metadata" },
    searchImages: { method: "POST", path: "/images/search" },
};

export const events = {
    "images.image.resized": readImageResizedData,
    "images.photo.added": readPhoto,
    "images.names.changed": readOddNames,
};

export const errors = {
    IMAGE_NOT_FOUND: 404,
    FOLDER_NOT_FOUND: 404,
    IMAGE_NAME_TAKEN: 409,
    FOLDER_NOT_EMPTY: 409,
};

export const headers = {
    IDEMPOTENCY_KEY: "idempotency-key",
    X_IMAGES_LEFT: "x-images-left",
};
