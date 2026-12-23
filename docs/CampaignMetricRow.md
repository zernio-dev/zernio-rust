# CampaignMetricRow

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | **String** |  | 
**ad_account_id** | **String** |  | 
**campaign_id** | **String** |  | 
**results** | Option<**std::collections::HashMap<String, f64>**> | Without metrics, each uploaded result metric summed over the range, by metric key. | [optional]
**name** | Option<**String**> | With metrics, the campaign name. null before its first sync. | [optional]
**currency** | Option<**String**> | With metrics, the ad account currency every money metric of this campaign is in. Campaigns of different ad accounts are never summed together. | [optional]
**metrics** | Option<[**models::AdMetrics**](AdMetrics.md)> | With metrics, only the asked metrics, summed over every ad of the campaign with rates recomputed from the sums. reach is deduplicated across the range for Meta and TikTok when the platform returns it, else it is the sum of the daily figures, which can be too high. | [optional]
**daily** | Option<[**Vec<models::CampaignMetricRowDailyInner>**](CampaignMetricRowDailyInner.md)> | With granularity=day, one point per day with delivery, each carrying date and the asked metrics. | [optional]
**last_synced_at** | Option<**String**> | With metrics, when the newest daily row of the campaign was synced. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


