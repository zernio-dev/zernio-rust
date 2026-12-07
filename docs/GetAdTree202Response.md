# GetAdTree202Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaigns** | Option<[**Vec<models::AdTreeCampaign>**](AdTreeCampaign.md)> |  | [optional]
**pagination** | Option<[**models::Pagination**](Pagination.md)> |  | [optional]
**synced_at** | Option<**String**> | When the most recently synced ad on this page was last read from the platform, or a later metrics refresh of an ad account on the page. UTC ending in Z, such as 2026-12-05T03:05:00.000Z. Other ads on the page can have older reads. Null before the first sync. | [optional]
**previous_range** | Option<[**models::GetAnalyticsDashboard200ResponseDateRange**](GetAnalyticsDashboard200ResponseDateRange.md)> |  | [optional]
**result_metrics** | Option<[**Vec<models::CampaignResultMetric>**](CampaignResultMetric.md)> | Only with `results=true`. Your metrics and formulas, to label each campaign's `results`. | [optional]
**backfill_pending** | **bool** | Always true on this response. Part of the requested range is still being backfilled; retry until the request returns 200. | 
**depth** | Option<**Depth**> | The `depth` this answer was built at (the request's, or `ad` by default). At `campaign` every `adSets[]` is empty and at `adset` every `ads[]` is empty, while the counts still count them. (enum: campaign, adset, ad) | [optional]
**depth_note** | Option<**String**> | Only when `depth` cut a level: what was left out and the `depth` that returns it, for example `adSets omitted at depth=campaign; pass depth=adset for ad sets or depth=ad for ad sets and ads.` | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


