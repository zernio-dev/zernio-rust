# AdKeywordListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Zernio keyword ID. Accepted as `keywordId` by PATCH/DELETE /v1/ads/keywords/{keywordId}. | [optional]
**platform_criterion_id** | Option<**String**> | Google ad_group_criterion.criterion_id. Unique only within its ad group (`adSetId`), not across the account. | [optional]
**resource_name** | Option<**String**> | Google resource name, customers/{adAccountId}/adGroupCriteria/{adSetId}~{platformCriterionId}. | [optional]
**account_id** | Option<**String**> | Account ID owning the sync | [optional]
**profile_id** | Option<**String**> | Profile the row belongs to: the profile of its owning connection (`accountId`); when that connection no longer exists, the requested profile (`profileId` filter) that reaches the row ad account, else the profile of the oldest connection of the row owner that reaches it. | [optional]
**platform** | Option<**Platform**> |  (enum: google) | [optional]
**ad_account_id** | Option<**String**> | Google customer ID | [optional]
**campaign_id** | Option<**String**> |  | [optional]
**campaign_name** | Option<**String**> |  | [optional]
**campaign_status** | Option<**String**> |  | [optional]
**ad_set_id** | Option<**String**> | Google ad group ID | [optional]
**ad_set_name** | Option<**String**> |  | [optional]
**ad_set_status** | Option<**String**> |  | [optional]
**keyword** | Option<**String**> |  | [optional]
**match_type** | Option<**MatchType**> |  (enum: exact, phrase, broad, unknown) | [optional]
**status** | Option<**Status**> |  (enum: active, paused) | [optional]
**negative** | Option<**bool**> |  | [optional]
**cpc_bid** | Option<**f64**> | Max CPC bid set on this keyword, in the ad account currency. Null when the keyword uses its ad group bid. Takes effect only under Manual CPC bidding. | [optional]
**quality_score** | Option<**i32**> | Deprecated, use `quality.score`. Google Quality Score, 1-10. Null when unrated. | [optional]
**quality** | Option<[**models::AdKeywordQuality**](AdKeywordQuality.md)> |  | [optional]
**synced_at** | Option<**String**> | When Zernio last read this keyword from Google: the last successful keyword sync of its ad account, or a later edit through Zernio. | [optional]
**metrics** | Option<[**models::AdKeywordListItemAllOfMetrics**](AdKeywordListItemAllOfMetrics.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


