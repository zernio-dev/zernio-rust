# AddAdKeywordsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Account ID (Google Ads) | 
**ad_set_id** | **String** | Google ad group ID to add the keywords to | 
**keywords** | [**Vec<models::AddAdKeywordsRequestKeywordsInner>**](AddAdKeywordsRequestKeywordsInner.md) |  | 
**negative** | Option<**bool**> | Add as ad-group-level negatives instead of positive keywords | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


