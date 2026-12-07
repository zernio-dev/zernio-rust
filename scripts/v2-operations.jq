def cursor_location:
  if .["x-pagination"] != "cursor" then "None"
  elif ([.parameters[]? | select(.in == "query" and .name == "cursor")] | length) > 0 then "Query"
  else "Body" end;

[
  .paths | to_entries[] | .key as $path
  | .value | to_entries[]
  | select(.key | IN("get", "post", "put", "patch", "delete"))
  | {
      method: (.key | ascii_upcase),
      path: $path,
      idempotencyRequired: (.value["x-idempotency"] == "required"),
      cursor: (.value | cursor_location)
    }
]
| sort_by(.path, .method)
| map("    Operation { method: \(.method | tojson), path: \(.path | tojson), idempotency_required: \(.idempotencyRequired), cursor: CursorLocation::\(.cursor) },")
| "use super::operations::{CursorLocation, Operation};\n\npub(crate) static OPERATIONS: &[Operation] = &[\n" + join("\n") + "\n];\n"
