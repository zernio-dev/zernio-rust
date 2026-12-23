# AdSetMetricRow

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | **String** |  | 
**ad_account_id** | **String** |  | 
**campaign_id** | Option<**String**> |  | 
**ad_set_id** | **String** |  | 
**name** | Option<**String**> | The ad set name. null before its first sync. | 
**currency** | Option<**String**> | The ad account currency every money metric of this ad set is in. Ad sets of different ad accounts are never summed together. | 
**metrics** | [**models::AdMetrics**](AdMetrics.md) | Only the asked metrics, summed over every ad of the ad set with rates recomputed from the sums. reach is deduplicated across the range for Meta and TikTok when the platform returns it, else it is the sum of the daily figures, which can be too high. | 
**daily** | Option<[**Vec<models::CampaignMetricRowDailyInner>**](CampaignMetricRowDailyInner.md)> | With granularity=day, one point per day with delivery, each carrying date and the asked metrics. | [optional]
**last_synced_at** | Option<**String**> | When the newest daily row of the ad set was synced. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


