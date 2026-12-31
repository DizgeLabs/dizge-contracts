// Generated from contracts/sample-text-search. Do not edit.

export interface SearchRequest {
    text: SearchText;
    order?: SearchOrder;
}

export type SearchOrder =
    | "newest"
    | "oldest";

export type SearchText = string;

// Each returns the value, or throws an error that names every problem.
export function readSearchRequest(value: unknown): SearchRequest;
export function readSearchOrder(value: unknown): SearchOrder;
export function readSearchText(value: unknown): SearchText;

/** The JSON Schema of this contract and of each one it uses, by file name. */
export const schemas: { [file: string]: object };
