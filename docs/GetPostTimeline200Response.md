# GetPostTimeline200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**post_id** | Option<**String**> | The postId that was requested | [optional]
**timeline** | Option<[**Vec<models::GetPostTimeline200ResponseTimelineInner>**](GetPostTimeline200ResponseTimelineInner.md)> |  | [optional]
**analytics_off** | Option<[**Vec<models::AnalyticsOffAccount>**](AnalyticsOffAccount.md)> | The X accounts of this post whose analytics sync does not run, so their rows stop at the last read. Absent when there are none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


