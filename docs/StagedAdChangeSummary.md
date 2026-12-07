# StagedAdChangeSummary

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The change id, used in /v1/ads/changes/{changeId}. | 
**r#type** | **Type** | Which write was staged. `operation` is a write staged as its request, named by `request`. (enum: campaign_status, ad_set_status, ad_status, campaign_update, ad_set_update, ad_update, campaign_targeting, ad_create, campaign_create, ad_set_create, operation) | 
**request** | Option<[**models::StagedAdChangeSummaryRequest**](StagedAdChangeSummaryRequest.md)> |  | [optional]
**status** | **Status** | The status the list was asked for. (enum: staged, failed) | 
**stale** | Option<**bool**> | Present and true on a staged change whose object was edited on the ad network after staging. Refresh it with PATCH /v1/ads/changes/{changeId}. | [optional]
**error** | Option<[**models::StagedAdChangeSummaryError**](StagedAdChangeSummaryError.md)> |  | [optional]
**platform** | **String** | The ad platform of the object, as the write route names it. | 
**account_id** | **String** | The connected account the write goes through. | 
**ad_account_id** | **String** | The ad account id on the platform. | 
**target_id** | Option<**String**> | The object the change applies to. Null for a create, whose object does not exist yet. | 
**target_name** | Option<**String**> | The name of the object when the change was staged, or the name a create will give it. Null when it is not known. | 
**creates** | **bool** | True when the change creates a new object. | 
**created_by** | **String** | The user who staged the change. | 
**created_at** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


