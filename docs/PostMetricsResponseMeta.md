# PostMetricsResponseMeta

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stale** | **bool** | True when the analytics backend was over capacity and part of this answer came from a stored copy instead of a live read. | 
**stale_since** | **String** | With stale=true: when the oldest stored copy used stopped being fresh. | 
**entity** | **Entity** |  (enum: posts) | 
**granularity** | **Granularity** |  (enum: total, day) | 
**from_date** | Option<**String**> |  | 
**to_date** | Option<**String**> |  | 
**missing_ids** | **Vec<String>** | Ids asked that match no published post the caller can read. | 
**total** | Option<**i32**> | With include=total: the posts the list holds, counted on the first page and carried by the cursor. | 
**sync_requested_account_ids** | Option<**Vec<String>**> | On a list of posts: the accounts this read queued for a fresh sync, because they were never synced or their stored numbers are over 90 minutes old. The answer holds the stored numbers; the synced ones arrive within minutes. | [optional]
**analytics_off** | Option<[**Vec<models::AnalyticsOffAccount>**](AnalyticsOffAccount.md)> | The X accounts read whose analytics sync does not run: their stored numbers are not refreshed, and their posts without any stay pending. On a list, on the first page. Absent when there are none, and on the groupBy and changedSince reads other than groupBy=post. | [optional]
**metrics_sample** | Option<[**models::PostMetricsResponseMetaAllOfMetricsSample**](PostMetricsResponseMetaAllOfMetricsSample.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


