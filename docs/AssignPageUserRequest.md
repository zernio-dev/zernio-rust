# AssignPageUserRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Zernio SocialAccount id used to resolve the Meta token. | 
**page_id** | **String** | Facebook Page id. | 
**business_id** | **String** | Business portfolio the user belongs to. | 
**user_id** | **String** | Business-scoped user id from GET /v1/ads/businesses/users. | 
**tasks** | **Vec<Tasks>** |  (enum: MANAGE, CREATE_CONTENT, MODERATE, MESSAGING, ADVERTISE, ANALYZE) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


