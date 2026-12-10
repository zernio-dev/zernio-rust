# UpdatePostRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**title** | Option<**String**> | Stored on the post for reference/display only. This field is NOT used as the video title when publishing. To set a YouTube video title, use platformSpecificData.title on the youtube platform target (falls back to the first line of content when omitted). | [optional]
**content** | Option<**String**> |  | [optional]
**media_items** | Option<[**Vec<models::MediaItem>**](MediaItem.md)> |  | [optional]
**platforms** | Option<[**Vec<models::UpdatePostRequestPlatformsInner>**](UpdatePostRequestPlatformsInner.md)> | Target platforms and accounts for this post. Each item must include platform and accountId. | [optional]
**scheduled_for** | Option<**String**> |  | [optional]
**publish_now** | Option<**bool**> | Publishes the post now. Without `platforms`, the post's platforms are kept as they are: when every platform left to publish has failed, this returns 409 `invalid_resource_state` and changes nothing. Republish failed platforms with `POST /v1/posts/{postId}/retry`. | [optional][default to false]
**is_draft** | Option<**bool**> | When omitted, the post keeps its current draft status. Send `false` to promote a draft to scheduled (combined with `scheduledFor`, `publishNow`, or a queue). | [optional]
**requires_approval** | Option<**bool**> | Send true on a draft to submit it for approval: it becomes pending_approval and publishes only after POST /v1/posts/{postId}/review approves it, and fires the post.pending_approval webhook. Cannot be combined with isDraft, publishNow, queuedFromProfile or queueId. Returns 409 when the post is not a draft. | [optional]
**timezone** | Option<**String**> |  | [optional]
**visibility** | Option<**Visibility**> |  (enum: public, private, unlisted) | [optional]
**tags** | Option<**Vec<String>**> |  | [optional]
**hashtags** | Option<**Vec<String>**> | Stored for reference only. Hashtags are NOT automatically appended to the caption when publishing. Include hashtags directly in the content field (platforms like Instagram only support hashtags as caption text). For YouTube keywords, use the tags field instead. | [optional]
**mentions** | Option<**Vec<String>**> |  | [optional]
**crossposting_enabled** | Option<**bool**> |  | [optional]
**metadata** | Option<**std::collections::HashMap<String, serde_json::Value>**> |  | [optional]
**external_id** | Option<**String**> | Your own identifier for this post (see `externalId` on create). Send `null` to clear it. Also accepted on published posts. | [optional]
**queued_from_profile** | Option<**String**> | Profile ID to schedule via queue. | [optional]
**queue_id** | Option<**String**> | Specific queue ID to use when scheduling via queue. | [optional]
**tiktok_settings** | Option<[**models::TikTokPlatformData**](TikTokPlatformData.md)> | Root-level TikTok settings applied to the TikTok platforms sent in the same request. Merged into each platform's platformSpecificData, with platform-specific settings taking precedence. Returns 400 if sent without a platforms array. | [optional]
**facebook_settings** | Option<[**models::FacebookSettings**](FacebookSettings.md)> | Root-level Facebook settings applied to the Facebook platforms sent in the same request. Merged into each platform's platformSpecificData.facebookSettings, with platform-specific settings taking precedence. Returns 400 if sent without a platforms array. | [optional]
**recycling** | Option<[**models::RecyclingConfig**](RecyclingConfig.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


