# PostPlatformError

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | Option<**i32**> | Numeric platform error code, when the platform sent one (Meta error code or TikTok Business API code). | [optional]
**subcode** | Option<**i32**> | Meta error_subcode, when Meta sent one. | [optional]
**reason** | Option<**String**> | Machine-readable failure reason returned by the platform (for example TikTok fail_reason such as spam_risk or file_format_check_failed). | [optional]
**publish_id** | Option<**String**> | Platform publish or upload id for the failed attempt (TikTok publish_id / share_id), when available. | [optional]
**request_id** | Option<**String**> | Platform request or log id (TikTok request_id / X-Tt-Logid) to quote in platform support tickets, when available. | [optional]
**message** | **String** | The platform's raw error message or media processing status text. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


