import type { ImageDto, ImageSize } from "dizge-contracts-sample-images";

export const ID = "0190b0c8-1111-7000-8000-000000000001";
export const TIME = "2026-12-31T09:00:00.204518Z";

export const size: ImageSize = {
  width: 640,
  height: 480,
  scale: 0.5,
  format: "png",
  public: true,
};

/** An image with every size ready. */
export const image: ImageDto = {
  imageId: ID,
  name: "beach",
  status: "done",
  uploadedAt: TIME,
  startedAt: TIME,
  finishedAt: TIME,
  error: null,
  folderId: null,
  folderName: null,
  sizes: [size],
  tags: ["sea", "sun"],
};

/** The message of the error that `read` throws, line by line. */
export function problemsOf(
  read: (value: unknown) => unknown,
  value: unknown,
): string[] {
  try {
    read(value);
  } catch (error) {
    return (error as Error).message.split("\n").sort();
  }
  throw new Error(`${JSON.stringify(value)} is not refused`);
}

export function without<T extends object>(record: T, field: keyof T): object {
  const { [field]: _, ...rest } = record;
  return rest;
}
