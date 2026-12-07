# \LogsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**export_logs**](LogsApi.md#export_logs) | **GET** /v1/logs/export | Export activity logs
[**get_log_facets**](LogsApi.md#get_log_facets) | **GET** /v1/logs/facets | Count activity logs by field value
[**get_log_histogram**](LogsApi.md#get_log_histogram) | **GET** /v1/logs/histogram | Count activity logs over time
[**list_logs**](LogsApi.md#list_logs) | **GET** /v1/logs | List activity logs



## export_logs

> String export_logs(format, r#type, status, platform, search, days, from, to, route, error, account_id, status_code, api_key_id, include_read_receipts)
Export activity logs

Downloads the logs matching the filters as one file, up to 5,000 rows, newest first. `format` picks NDJSON (one JSON log per line, the default), CSV or a JSON array. The response carries `Content-Disposition: attachment` with a `logs-<timestamp>.<ext>` filename.  Rows have the fields of `GET /v1/logs` items. CSV columns are the fields that hold a value in at least one row; object values are written as JSON.  Filters take the values of `GET /v1/logs`. `type`, `status` and `platform` also take a comma-separated list, and a value prefixed with `!` excludes it (`!messaging`). A restricted API key only exports the log types its resource groups allow.  Unknown query parameters are rejected with 400. Legacy aliases remain accepted: `account_id`, `status_code`, `api_key_id` and `include_read_receipts`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**format** | Option<**String**> | File format |  |[default to ndjson]
**r#type** | Option<**String**> | Log category, as on `GET /v1/logs`. `all` exports every category. |  |[default to all]
**status** | Option<**String**> | Filter by status |  |
**platform** | Option<**String**> | Filter by platform |  |
**search** | Option<**String**> | Free-text search across log fields |  |
**days** | Option<**i32**> | Number of days to look back (max 90) |  |[default to 7]
**from** | Option<**String**> | Precise start instant (ISO 8601); narrows within the day range |  |
**to** | Option<**String**> | Precise end instant (ISO 8601) |  |
**route** | Option<**String**> | Filter API request logs by route pattern (e.g. /v1/posts/{postId}) |  |
**error** | Option<**String**> | Filter failed logs by error message |  |
**account_id** | Option<**String**> | Filter by connected account ID |  |
**status_code** | Option<**String**> | Filter by exact HTTP status code (api_request logs) |  |
**api_key_id** | Option<**String**> | Filter by the API key that made the request (api_request logs) |  |
**include_read_receipts** | Option<**bool**> | Include message.read / message.delivered events (hidden by default for messaging logs) |  |[default to false]

### Return type

**String**

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/x-ndjson, text/csv, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_log_facets

> models::GetLogFacets200Response get_log_facets(days, from, search, include_read_receipts)
Count activity logs by field value

Counts the logs of the last `days` days per value of each filter of `GET /v1/logs` (status, type, platform, route, account, error, status code, API key), across every log type, with readable names for the accounts and API keys counted. Use the values to build `GET /v1/logs` filters.  Route, account, error and API key list the most frequent values only; their `*Total` field says how many distinct values the window holds. A restricted API key only counts the log types its resource groups allow.  Unknown query parameters are rejected with 400. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**days** | Option<**i32**> | Number of days to look back (max 90) |  |[default to 7]
**from** | Option<**String**> | Precise start instant (ISO 8601); narrows within the day range |  |
**search** | Option<**String**> | Free-text search across log fields |  |
**include_read_receipts** | Option<**bool**> | Include message.read / message.delivered events (hidden by default for messaging logs) |  |[default to false]

### Return type

[**models::GetLogFacets200Response**](getLogFacets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_log_histogram

> models::GetWebhookLogHistogram200Response get_log_histogram(r#type, status, platform, days, bucket_seconds, from, to, route, error, account_id, status_code, api_key_id, include_read_receipts)
Count activity logs over time

The logs matching the filters in time buckets of `bucketSeconds`, oldest first, with how many failed.  Filters take the values of `GET /v1/logs`; `type`, `status` and `platform` also take a comma-separated list, and a value prefixed with `!` excludes it. A restricted API key only counts the log types its resource groups allow.  Unknown query parameters are rejected with 400. Legacy aliases remain accepted: `account_id`, `status_code`, `api_key_id`, `include_read_receipts` and `bucket_seconds`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**r#type** | Option<**String**> | Log category, as on `GET /v1/logs`. `all` counts every category. |  |[default to all]
**status** | Option<**String**> | Filter by status |  |
**platform** | Option<**String**> | Filter by platform |  |
**days** | Option<**i32**> | Number of days to look back (max 90) |  |[default to 7]
**bucket_seconds** | Option<**i32**> | Bucket width in seconds (minimum 60; 3600 is hourly) |  |[default to 3600]
**from** | Option<**String**> | Precise start instant (ISO 8601); narrows within the day range |  |
**to** | Option<**String**> | Precise end instant (ISO 8601) |  |
**route** | Option<**String**> | Filter API request logs by route pattern (e.g. /v1/posts/{postId}) |  |
**error** | Option<**String**> | Filter failed logs by error message |  |
**account_id** | Option<**String**> | Filter by connected account ID |  |
**status_code** | Option<**String**> | Filter by exact HTTP status code (api_request logs) |  |
**api_key_id** | Option<**String**> | Filter by the API key that made the request (api_request logs) |  |
**include_read_receipts** | Option<**bool**> | Include message.read / message.delivered events (hidden by default for messaging logs) |  |[default to false]

### Return type

[**models::GetWebhookLogHistogram200Response**](getWebhookLogHistogram_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_logs

> models::ListLogs200Response list_logs(r#type, status, platform, action, search, days, limit, skip, account_id, event, request_id, from, to, status_code, api_key_id, profile_id, include_read_receipts)
List activity logs

Unified logs endpoint. Returns logs for publishing, connections, webhooks, and messaging. Filter by type, platform, status, and time range. Logs are retained for 90 days. Legacy query aliases remain accepted: `account_id` for `accountId`, `request_id` for `requestId`, `status_code` for `statusCode`, `api_key_id` for `apiKeyId`, and `include_read_receipts` for `includeReadReceipts`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**r#type** | Option<**String**> | Log category to query. Use `all` for the unified view across every category, or `api_request` for your API request logs (method, path, status, latency).  |  |[default to publishing]
**status** | Option<**String**> | Filter by status |  |
**platform** | Option<**String**> | Filter by platform |  |
**action** | Option<**String**> | Filter by action (e.g., post.published, message.sent, message.media_download_failed, account.connected, webhook.delivered) |  |
**search** | Option<**String**> | Free-text search across log fields |  |
**days** | Option<**i32**> | Number of days to look back (max 90) |  |[default to 90]
**limit** | Option<**i32**> | Maximum number of logs to return (max 100) |  |[default to 50]
**skip** | Option<**i32**> | Number of logs to skip (for pagination) |  |[default to 0]
**account_id** | Option<**String**> | Filter by connected account ID |  |
**event** | Option<**String**> | Filter webhook logs by event (e.g. post.published, message.received) |  |
**request_id** | Option<**String**> | Correlation ID. Returns every log spawned by a single API request |  |
**from** | Option<**String**> | Precise start instant (ISO 8601); narrows within the day range |  |
**to** | Option<**String**> | Precise end instant (ISO 8601) |  |
**status_code** | Option<**i32**> | Filter by exact HTTP status code (api_request logs) |  |
**api_key_id** | Option<**String**> | Filter by the API key that made the request (api_request logs) |  |
**profile_id** | Option<**String**> | Filter by profile: every log type carries the profile it belongs to, and an API request log carries the profileId the call named |  |
**include_read_receipts** | Option<**bool**> | Include message.read / message.delivered events (hidden by default for messaging logs) |  |[default to false]

### Return type

[**models::ListLogs200Response**](listLogs_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

