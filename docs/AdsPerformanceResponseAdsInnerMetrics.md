# AdsPerformanceResponseAdsInnerMetrics

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**spend** | Option<**f64**> | In the ad's currency. | [optional]
**impressions** | Option<**i32**> |  | [optional]
**reach** | Option<**i32**> | People who saw the ad. De-duplicated over the range on Meta and TikTok when the platform returns it; otherwise, and on other networks, the sum of each day's reach, which counts a person once per day. | [optional]
**frequency** | Option<**f64**> | Average times each person saw the ad: `impressions / reach`. 0 when the platform reports no reach. | [optional]
**clicks** | Option<**i32**> |  | [optional]
**ctr** | Option<**f64**> | Percent. | [optional]
**conversions** | Option<**f64**> | Results over the range (see AdMetrics.conversions). | [optional]
**cost_per_conversion** | Option<**f64**> |  | [optional]
**purchase_value** | Option<**f64**> |  | [optional]
**roas** | Option<**f64**> |  | [optional]
**conversions_by_type** | Option<**std::collections::HashMap<String, f64>**> | `conversions` split by what was counted (Meta action_type, Google conversion action name or Microsoft Ads conversion goal name). Reddit lists every standard event (`purchase`, `lead`, `sign_up`, `add_to_cart`, `add_to_wishlist`, `page_visit`, `view_content`, `search`, `custom`), each click-through plus view-through, so only the key event's entry is part of `conversions`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


