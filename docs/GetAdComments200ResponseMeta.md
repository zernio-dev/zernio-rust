# GetAdComments200ResponseMeta

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | **Platform** | Platform of the comments. (enum: facebook, instagram, tiktok, linkedin) | 
**post_urn** | Option<**String**> | LinkedIn-only. The post the ad promotes, whose comments these are. | [optional]
**linkedin_account_id** | Option<**String**> | LinkedIn-only. The connected LinkedIn account (Company Page or personal profile) these comments were read through. Pass it as `accountId` (with `postUrn` as the postId) to /v1/inbox/comments to reply or delete. | [optional]
**placement** | Option<**Placement**> | The placement these comments are for, useful when you didn't pass ?placement= and want to know which one you got. (enum: facebook, instagram) | [optional]
**ad_id** | Option<**String**> | Internal Zernio ad ID. Null when the id you passed is a Meta post that Zernio found as an ad's dark post but holds no ad for. | 
**platform_ad_id** | Option<**String**> | Platform ad ID. | [optional]
**effective_story_id** | Option<**String**> | Underlying post ID the comments belong to. effective_object_story_id for the Facebook side, effective_instagram_media_id for the Instagram side. | [optional]
**tiktok_item_id** | Option<**String**> | TikTok-only video item ID from stored ad fields or returned comments. Null does not prevent listing; ad details are not fetched to populate it. | [optional]
**since** | Option<[**String**](String.md)> | TikTok-only resolved start date. | [optional]
**until** | Option<[**String**](String.md)> | TikTok-only resolved end date. | [optional]
**facebook_account_id** | Option<**String**> | Facebook-only. The connected Facebook Page SocialAccount these comments were read through. Pass it as `accountId` (with `effectiveStoryId` as the postId) to /v1/inbox/comments to reply/hide/delete. Null when no connected Page was used (then moderation isn't possible). | [optional]
**instagram_user_id** | Option<**String**> | Instagram-only. The Instagram-scoped business ID that owns the boosted media (creative.instagram_user_id). | [optional]
**instagram_permalink** | Option<**String**> | Instagram-only. Public permalink of the boosted IG post (creative.instagram_permalink_url). | [optional]
**instagram_account_id** | Option<**String**> | Instagram-only. The connected Instagram SocialAccount these comments were read through. Pass it as `accountId` (with `effectiveStoryId` as the postId) to /v1/inbox/comments to reply/hide/delete. | [optional]
**account_id** | Option<**String**> | Account ID (ads SocialAccount). Null when no ads connection is linked, for example a dark post whose Page has no Meta Ads connection. | 
**last_updated** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


