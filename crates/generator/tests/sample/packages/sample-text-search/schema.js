export default {
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$comment": "Generated from contracts/sample-text-search. Do not edit.",
  "$defs": {
    "SearchRequest": {
      "type": "object",
      "properties": {
        "text": {
          "$ref": "#/$defs/SearchText"
        },
        "order": {
          "$ref": "#/$defs/SearchOrder"
        }
      },
      "required": [
        "text"
      ],
      "additionalProperties": false
    },
    "SearchOrder": {
      "enum": [
        "newest",
        "oldest"
      ]
    },
    "SearchText": {
      "type": "string",
      "maxLength": 20,
      "allOf": [
        {
          "pattern": "[^\\u0009-\\u000d\\u001c-\\u0020\\u0085\\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000]"
        }
      ]
    }
  }
}
