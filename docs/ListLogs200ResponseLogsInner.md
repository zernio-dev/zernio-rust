# ListLogs200ResponseLogsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | Option<**String**> | Log category (publishing, connections, webhooks, messaging) | [optional]
**action** | Option<**String**> | Specific action (post.published, message.sent, account.connected, etc.) | [optional]
**user_id** | Option<**String**> |  | [optional]
**platform** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**profile_id** | Option<**String**> | The profile the entry belongs to; on API request logs, the profileId the call named in its query or body | [optional]
**operation_id** | Option<**String**> | API request logs only: the operationId of the public operation the request hit (e.g. createPost), absent for routes outside this spec | [optional]
**status** | Option<**Status**> |  (enum: success, failed, pending, skipped) | [optional]
**status_code** | Option<**i32**> |  | [optional]
**error_message** | Option<**String**> |  | [optional]
**error_code** | Option<**String**> | Stable machine-readable error code. On failed publishing logs, carries the platform error code or fail_reason (for example TikTok spam_risk or file_format_check_failed) when the platform returned one. | [optional]
**duration_ms** | Option<**i32**> |  | [optional]
**endpoint** | Option<**String**> | The API endpoint that triggered this log | [optional]
**request_body** | Option<**String**> | Request JSON (truncated to 5KB) | [optional]
**response_body** | Option<**String**> | Response JSON (truncated to 10KB) | [optional]
**created_at** | Option<**String**> |  | [optional]
**metadata** | Option<**String**> | Additional context as JSON string | [optional]
**request_id** | Option<**String**> | Correlation ID linking every log from one API request (api_request logs) | [optional]
**api_key_id** | Option<**String**> | The API key that made the request (api_request logs) | [optional]
**method** | Option<**String**> | HTTP method (api_request logs) | [optional]
**path** | Option<**String**> | Request path (api_request logs) | [optional]
**ip_address** | Option<**String**> | Client IP address (api_request logs) | [optional]
**user_agent** | Option<**String**> | Client user-agent (api_request logs) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


