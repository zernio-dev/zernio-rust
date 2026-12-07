# GoogleAdLabelAssignments

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Zernio SocialAccount id (Google Ads) | 
**ad_account_id** | Option<**String**> | Google customer id. Required when the connection has multiple customers. | [optional]
**customer_id** | Option<**String**> | Alias of adAccountId | [optional]
**campaign_ids** | Option<**Vec<String>**> | Google campaign ids | [optional]
**ad_set_ids** | Option<**Vec<String>**> | Google ad group ids | [optional]
**ad_ids** | Option<**Vec<String>**> | Google ad group ad ids, {adGroupId}~{adId} | [optional]
**keyword_ids** | Option<**Vec<String>**> | Google keyword criterion ids, {adGroupId}~{criterionId} | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


