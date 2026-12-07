# UpdatePostRequestPlatformsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | **String** |  | 
**account_id** | **String** |  | 
**custom_content** | Option<**String**> | Platform-specific text override. | [optional]
**custom_media** | Option<[**Vec<models::MediaItem>**](MediaItem.md)> | On update, an omitted customMedia keeps the stored per-platform media; send [] to clear it. | [optional]
**scheduled_for** | Option<**String**> | Optional per-platform scheduled time override.  With a top-level scheduledFor in the same request, the override is kept. Exception: a date sent back unchanged (same instant, or same wall-clock time in the previous timezone) that matched the post time or is already past follows the new top-level scheduledFor.  When omitted, the entry takes the top-level scheduledFor. Without one, it keeps its current time if still in the future, otherwise the post's scheduledFor if in the future, otherwise the earliest scheduledFor sent in this request.  A past time is accepted and not published in the request. An entry due within the last 7 days is published at the next scheduler run; one more than 7 days in the past is not published and is marked failed. | [optional]
**platform_specific_data** | Option<**std::collections::HashMap<String, serde_json::Value>**> | A <platform>Settings namespace (e.g. facebookSettings, tiktokSettings) omitted from the request is preserved from the stored post. Sending the key replaces the whole namespace; it is not deep-merged. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


