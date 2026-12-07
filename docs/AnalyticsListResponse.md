# AnalyticsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**overview** | Option<[**models::AnalyticsOverview**](AnalyticsOverview.md)> |  | [optional]
**posts** | Option<[**Vec<models::AnalyticsListResponsePostsInner>**](AnalyticsListResponsePostsInner.md)> |  | [optional]
**pagination** | Option<[**models::Pagination**](Pagination.md)> |  | [optional]
**accounts** | Option<[**Vec<models::SocialAccount>**](SocialAccount.md)> | Connected accounts (followerCount and followersLastUpdated only included if user has analytics access) | [optional]
**has_analytics_access** | Option<**bool**> | Whether user has analytics access | [optional]
**analytics_off** | Option<[**Vec<models::AnalyticsOffAccount>**](AnalyticsOffAccount.md)> | The X accounts this list covers (after its platform, profile and account filters) whose analytics sync does not run: their numbers stay as of the last read. Also sent with `view=summary`. Absent when there are none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


