export default {
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$comment": "Generated from contracts/sample-images. Do not edit.",
  "$defs": {
    "Folder": {
      "type": "object",
      "properties": {
        "name": {
          "type": "string"
        },
        "folders": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Folder"
          }
        },
        "imageIds": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "array",
            "items": {
              "type": "string",
              "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
            }
          }
        }
      },
      "required": [
        "name",
        "folders",
        "imageIds"
      ],
      "additionalProperties": false,
      "description": "Has folders of its own."
    },
    "CreateImageRequest": {
      "type": "object",
      "properties": {
        "name": {
          "$ref": "#/$defs/ImageName"
        },
        "media": {
          "$ref": "#/$defs/Media"
        },
        "metadata": {
          "$ref": "#/$defs/Metadata"
        }
      },
      "required": [
        "name",
        "media"
      ],
      "additionalProperties": false
    },
    "Draft": {
      "type": "object",
      "properties": {
        "content": {},
        "earlier": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "array",
            "items": {}
          }
        },
        "preview": {
          "$ref": "#/$defs/ImageSize"
        }
      },
      "required": [
        "content",
        "preview"
      ],
      "additionalProperties": false,
      "description": "Something that is not saved yet."
    },
    "ImageDto": {
      "type": "object",
      "properties": {
        "imageId": {
          "type": "string",
          "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
        },
        "name": {
          "$ref": "#/$defs/ImageName"
        },
        "caption": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string"
          }
        },
        "status": {
          "$ref": "#/$defs/ImageStatus"
        },
        "uploadedAt": {
          "type": "string",
          "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
        },
        "startedAt": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
          }
        },
        "finishedAt": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
          }
        },
        "error": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/ImageError"
          }
        },
        "folderId": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
          }
        },
        "folderName": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string"
          }
        },
        "position": {
          "type": "integer",
          "description": "The place in its folder.",
          "minimum": 0
        },
        "sizes": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ImageSize"
          }
        },
        "tags": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/Tags"
          }
        }
      },
      "required": [
        "imageId",
        "name",
        "status",
        "uploadedAt",
        "startedAt",
        "finishedAt",
        "error",
        "folderId",
        "folderName",
        "sizes",
        "tags"
      ],
      "additionalProperties": false,
      "description": "An image and what became of it.\nIts sizes are at `/images/*/sizes`.\n",
      "allOf": [
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "queued"
                  },
                  {
                    "const": "paused"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "startedAt": {
                "type": "null"
              },
              "finishedAt": {
                "type": "null"
              },
              "error": {
                "type": "null"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "resizing"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "startedAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              },
              "finishedAt": {
                "type": "null"
              },
              "error": {
                "type": "null"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "done"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "startedAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              },
              "finishedAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              },
              "error": {
                "type": "null"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "failed"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "finishedAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              },
              "error": {
                "$ref": "#/$defs/ImageError"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "folderId": {
                "anyOf": [
                  {
                    "not": {
                      "type": "null"
                    }
                  }
                ]
              }
            },
            "required": [
              "folderId"
            ]
          },
          "then": {
            "properties": {
              "folderName": {
                "type": "string"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "folderId": {
                "anyOf": [
                  {
                    "type": "null"
                  }
                ]
              }
            },
            "required": [
              "folderId"
            ]
          },
          "then": {
            "properties": {
              "folderName": {
                "type": "null"
              },
              "position": false
            }
          }
        }
      ]
    },
    "ImageStatus": {
      "enum": [
        "queued",
        "paused",
        "resizing",
        "done",
        "failed"
      ]
    },
    "ImageError": {
      "enum": [
        "too-large",
        "unreadable",
        "timeout"
      ]
    },
    "ImageFilter": {
      "anyOf": [
        {
          "$ref": "#/$defs/FilterByTag"
        },
        {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ImageFilter"
          }
        }
      ],
      "description": "A tag, or a list of filters."
    },
    "FilterByTag": {
      "type": "object",
      "properties": {
        "tag": {
          "$ref": "#/$defs/Tag"
        }
      },
      "required": [
        "tag"
      ],
      "additionalProperties": false
    },
    "ImageSize": {
      "type": "object",
      "properties": {
        "width": {
          "$ref": "#/$defs/Pixels"
        },
        "height": {
          "$ref": "#/$defs/Pixels"
        },
        "scale": {
          "type": "number",
          "minimum": 0,
          "maximum": 4
        },
        "format": {
          "enum": [
            "png",
            "webp"
          ]
        },
        "public": {
          "type": "boolean"
        },
        "colors": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "minItems": 1,
          "maxItems": 2,
          "uniqueItems": true
        }
      },
      "required": [
        "width",
        "height",
        "scale",
        "format",
        "public"
      ],
      "additionalProperties": false
    },
    "ListImagesQuery": {
      "type": "object",
      "properties": {
        "status": {
          "$ref": "#/$defs/ImageStatus"
        },
        "cursor": {
          "type": "string"
        },
        "page": {
          "type": "integer",
          "minimum": 1
        },
        "before": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
          }
        }
      },
      "required": [],
      "additionalProperties": false,
      "allOf": [
        {
          "not": {
            "properties": {
              "cursor": {
                "not": {
                  "type": "null"
                }
              },
              "page": {
                "not": {
                  "type": "null"
                }
              }
            },
            "required": [
              "cursor",
              "page"
            ]
          }
        },
        {
          "not": {
            "properties": {
              "cursor": {
                "not": {
                  "type": "null"
                }
              },
              "before": {
                "not": {
                  "type": "null"
                }
              }
            },
            "required": [
              "cursor",
              "before"
            ]
          }
        },
        {
          "not": {
            "properties": {
              "page": {
                "not": {
                  "type": "null"
                }
              },
              "before": {
                "not": {
                  "type": "null"
                }
              }
            },
            "required": [
              "page",
              "before"
            ]
          }
        }
      ]
    },
    "Metadata": {
      "type": "object",
      "properties": {
        "camera": {
          "type": "string"
        },
        "lens": {
          "type": "object"
        },
        "raw": {}
      },
      "required": [
        "camera",
        "raw"
      ],
      "additionalProperties": true,
      "description": "What the camera wrote. Every camera has fields of its own."
    },
    "OddNames": {
      "type": "object",
      "properties": {
        "type": {
          "type": "string"
        },
        "self": {
          "enum": [
            "self",
            "2",
            "low-light"
          ]
        },
        "2x": {
          "type": "boolean"
        },
        "x-image.id": {
          "type": "string",
          "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
        },
        "imageURL": {
          "type": "string"
        },
        "constructor": {}
      },
      "required": [
        "type",
        "self",
        "2x",
        "imageURL",
        "constructor"
      ],
      "additionalProperties": false,
      "description": "Names that a language keeps for itself or cannot write."
    },
    "PreviewRequest": {
      "type": "object",
      "properties": {
        "kind": {
          "enum": [
            "photo",
            "drawing",
            "any",
            "none"
          ]
        },
        "media": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/Media"
          }
        },
        "size": {
          "$ref": "#/$defs/ImageSize"
        }
      },
      "required": [
        "kind",
        "media"
      ],
      "additionalProperties": false,
      "allOf": [
        {
          "if": {
            "properties": {
              "kind": {
                "anyOf": [
                  {
                    "const": "photo"
                  }
                ]
              }
            },
            "required": [
              "kind"
            ]
          },
          "then": {
            "properties": {
              "media": {
                "$ref": "#/$defs/Photo"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "kind": {
                "anyOf": [
                  {
                    "const": "drawing"
                  }
                ]
              }
            },
            "required": [
              "kind"
            ]
          },
          "then": {
            "properties": {
              "media": {
                "$ref": "#/$defs/Drawing"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "kind": {
                "anyOf": [
                  {
                    "const": "any"
                  }
                ]
              }
            },
            "required": [
              "kind"
            ]
          },
          "then": {
            "properties": {}
          }
        },
        {
          "if": {
            "properties": {
              "kind": {
                "anyOf": [
                  {
                    "const": "none"
                  }
                ]
              }
            },
            "required": [
              "kind"
            ]
          },
          "then": {
            "properties": {
              "media": {
                "type": "null"
              },
              "size": false
            }
          }
        }
      ]
    },
    "ResizeAttempt": {
      "type": "object",
      "properties": {
        "error": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/ImageError"
          }
        },
        "retryAt": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
          }
        }
      },
      "required": [
        "error",
        "retryAt"
      ],
      "additionalProperties": false,
      "allOf": [
        {
          "if": {
            "properties": {
              "error": {
                "anyOf": [
                  {
                    "const": "timeout"
                  }
                ]
              }
            },
            "required": [
              "error"
            ]
          },
          "then": {
            "properties": {
              "retryAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "error": {
                "anyOf": [
                  {
                    "const": "too-large"
                  }
                ]
              }
            },
            "required": [
              "error"
            ]
          },
          "then": {
            "properties": {}
          }
        },
        {
          "if": {
            "properties": {
              "error": {
                "anyOf": [
                  {
                    "const": "unreadable"
                  },
                  {
                    "type": "null"
                  }
                ]
              }
            },
            "required": [
              "error"
            ]
          },
          "then": {
            "properties": {
              "retryAt": {
                "type": "null"
              }
            }
          }
        }
      ]
    },
    "SearchAnswer": {
      "type": "object",
      "properties": {
        "best": {
          "if": {
            "type": "null"
          },
          "else": {}
        },
        "others": {
          "type": "array",
          "items": {},
          "maxItems": 50
        },
        "total": {
          "type": "integer",
          "minimum": 0
        }
      },
      "required": [
        "best",
        "others",
        "total"
      ],
      "additionalProperties": false,
      "description": "What a search found."
    },
    "SearchImagesRequest": {
      "type": "object",
      "properties": {
        "search": {
          "$ref": "sample-text-search.json#/$defs/SearchRequest"
        },
        "without": {
          "type": "array",
          "items": {
            "$ref": "sample-text-search.json#/$defs/SearchText"
          }
        },
        "filter": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/ImageFilter"
          }
        }
      },
      "required": [
        "search"
      ],
      "additionalProperties": false
    },
    "UpdateImageRequest": {
      "type": "object",
      "properties": {
        "name": {
          "$ref": "#/$defs/ImageName"
        },
        "caption": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string"
          },
          "minLength": 3,
          "maxLength": 9,
          "allOf": [
            {
              "pattern": "[^\\u0009-\\u000d\\u001c-\\u0020\\u0085\\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000]"
            }
          ]
        },
        "tags": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/Tags"
          }
        }
      },
      "required": [],
      "additionalProperties": false,
      "description": "An absent field stays as it is, a null empties it."
    },
    "Drawing": {
      "type": "object",
      "properties": {
        "type": {
          "enum": [
            "sketch",
            "painting"
          ]
        }
      },
      "required": [
        "type"
      ],
      "allOf": [
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "sketch"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/Sketch"
          }
        },
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "painting"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/Painting"
          }
        }
      ]
    },
    "Sketch": {
      "type": "object",
      "properties": {
        "type": {
          "const": "sketch"
        }
      },
      "required": [
        "type"
      ],
      "additionalProperties": false,
      "description": "Has nothing but its tag."
    },
    "Painting": {
      "type": "object",
      "properties": {
        "type": {
          "const": "painting"
        },
        "colors": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "type",
        "colors"
      ],
      "additionalProperties": true
    },
    "Link": {
      "type": "object",
      "properties": {
        "url": {
          "type": "string"
        }
      },
      "required": [
        "url"
      ],
      "additionalProperties": false,
      "description": "The only one without a tag."
    },
    "Media": {
      "type": "object",
      "properties": {
        "type": {
          "enum": [
            "photo",
            "sketch",
            "painting"
          ]
        }
      },
      "required": [],
      "allOf": [
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "photo"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/Photo"
          }
        },
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "sketch"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/Sketch"
          }
        },
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "painting"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/Painting"
          }
        },
        {
          "if": {
            "type": "object",
            "not": {
              "required": [
                "type"
              ]
            }
          },
          "then": {
            "$ref": "#/$defs/Link"
          }
        }
      ],
      "description": "Whatever becomes an image."
    },
    "Photo": {
      "type": "object",
      "properties": {
        "type": {
          "const": "photo"
        },
        "width": {
          "$ref": "#/$defs/Pixels"
        },
        "metadata": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/Metadata"
          }
        }
      },
      "required": [
        "type",
        "width"
      ],
      "additionalProperties": false
    },
    "ImagePlace": {
      "type": "object",
      "properties": {
        "folderId": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
          }
        },
        "position": {
          "type": "integer"
        }
      },
      "required": [
        "folderId"
      ],
      "additionalProperties": false,
      "allOf": [
        {
          "if": {
            "properties": {
              "folderId": {
                "anyOf": [
                  {
                    "not": {
                      "type": "null"
                    }
                  }
                ]
              }
            },
            "required": [
              "folderId"
            ]
          },
          "then": {
            "properties": {
              "position": {
                "type": "integer"
              }
            },
            "required": [
              "position"
            ]
          }
        },
        {
          "if": {
            "properties": {
              "folderId": {
                "anyOf": [
                  {
                    "type": "null"
                  }
                ]
              }
            },
            "required": [
              "folderId"
            ]
          },
          "then": {
            "properties": {
              "position": false
            }
          }
        }
      ]
    },
    "ImageSource": {
      "type": "object",
      "properties": {
        "type": {
          "enum": [
            "file",
            "web"
          ]
        }
      },
      "required": [
        "type"
      ],
      "allOf": [
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "file"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/UploadedFile"
          }
        },
        {
          "if": {
            "type": "object",
            "properties": {
              "type": {
                "const": "web"
              }
            },
            "required": [
              "type"
            ]
          },
          "then": {
            "$ref": "#/$defs/WebAddress"
          }
        }
      ]
    },
    "UploadedFile": {
      "type": "object",
      "properties": {
        "type": {
          "const": "file"
        },
        "fileName": {
          "type": "string"
        }
      },
      "required": [
        "type",
        "fileName"
      ],
      "additionalProperties": false
    },
    "WebAddress": {
      "type": "object",
      "properties": {
        "type": {
          "const": "web"
        },
        "url": {
          "type": "string"
        }
      },
      "required": [
        "type",
        "url"
      ],
      "additionalProperties": false
    },
    "ImageVersion": {
      "type": "object",
      "properties": {
        "imageId": {
          "type": "string",
          "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
        },
        "madeFrom": {
          "if": {
            "type": "null"
          },
          "else": {
            "$ref": "#/$defs/ImageVersion"
          }
        }
      },
      "required": [
        "imageId",
        "madeFrom"
      ],
      "additionalProperties": false,
      "description": "An image, and the one it was made from."
    },
    "RenameImageRequest": {
      "type": "object",
      "properties": {
        "name": {
          "$ref": "#/$defs/ImageName"
        },
        "note": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string"
          }
        }
      },
      "required": [
        "name"
      ],
      "additionalProperties": false
    },
    "ImageName": {
      "type": "string",
      "maxLength": 20,
      "allOf": [
        {
          "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$",
          "description": "small letters, digits and hyphens"
        }
      ]
    },
    "ResizeJob": {
      "type": "object",
      "properties": {
        "status": {
          "enum": [
            "queued",
            "done",
            "failed"
          ]
        },
        "finishedAt": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string",
            "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
          }
        },
        "error": {
          "if": {
            "type": "null"
          },
          "else": {
            "type": "string"
          }
        }
      },
      "required": [
        "status",
        "finishedAt",
        "error"
      ],
      "additionalProperties": false,
      "allOf": [
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "queued"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "finishedAt": {
                "type": "null"
              },
              "error": {
                "type": "null"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "done"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "finishedAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              },
              "error": {
                "type": "null"
              }
            }
          }
        },
        {
          "if": {
            "properties": {
              "status": {
                "anyOf": [
                  {
                    "const": "failed"
                  }
                ]
              }
            },
            "required": [
              "status"
            ]
          },
          "then": {
            "properties": {
              "finishedAt": {
                "type": "string",
                "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$"
              },
              "error": {
                "type": "string"
              }
            }
          }
        }
      ]
    },
    "Pixels": {
      "type": "integer",
      "minimum": 1,
      "maximum": 9000
    },
    "Tag": {
      "type": "string",
      "minLength": 2,
      "maxLength": 8
    },
    "Tags": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Tag"
      },
      "minItems": 1,
      "maxItems": 3,
      "uniqueItems": true
    },
    "ImageResizedData": {
      "type": "object",
      "properties": {
        "imageId": {
          "type": "string",
          "pattern": "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
        },
        "sizes": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ImageSize"
          }
        }
      },
      "required": [
        "imageId",
        "sizes"
      ],
      "additionalProperties": false
    }
  }
}
