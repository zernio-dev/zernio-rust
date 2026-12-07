# ListAdAudiences200ResponseAudiencesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | The Zernio audience id. Pass this as audienceId on GET /v1/ads/audiences/{audienceId} and the companies/users upload endpoints. Null when the audience was not created through Zernio. | [optional]
**account_id** | Option<**String**> | Account the audience was created against. Returned for saved_targeting items. | [optional]
**platform_audience_id** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**r#type** | Option<**Type**> | `reddit_engagement`, `third_party` and `in_market` are listed from Reddit (engagement retargeting, and Reddit's own audiences) so they can be targeted. Zernio cannot create them. (enum: customer_list, company_list, engagement, meta_engagement, tiktok_engagement, pinterest_engagement, website, website_retargeting, lookalike, saved_targeting, reddit_engagement, third_party, in_market) | [optional]
**spec** | Option<[**models::TargetingSpec**](TargetingSpec.md)> | Present (and the only meaningful payload) when `type` is `saved_targeting`. Null for uploaded/derived audience types. | [optional]
**platform** | Option<**String**> |  | [optional]
**size** | Option<**i32**> |  | [optional]
**summary** | Option<**String**> | Who the audience contains, in one line (e.g. '1% lookalike of Customers in US' or 'All website visitors, last 30 days'). Meta only. | [optional]
**status** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


