# SavedTargetingAudience

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**r#type** | **Type** |  (enum: saved_targeting) | 
**account_id** | **String** | Account ID on the target ad platform. | 
**name** | **String** |  | 
**description** | Option<**String**> |  | [optional]
**spec** | Option<[**models::TargetingSpec**](TargetingSpec.md)> | The targeting spec to store. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


