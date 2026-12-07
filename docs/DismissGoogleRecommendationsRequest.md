# DismissGoogleRecommendationsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Google ads SocialAccount id. | 
**ad_account_id** | Option<**String**> | Google customer id, digits only. Required when the connection has several customers. | [optional]
**resource_names** | **Vec<String>** | Recommendation resource names from the list, or their ids. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


