# BulkUpdateAdCampaignStatusRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**status** | **Status** |  (enum: active, paused) | 
**campaigns** | [**Vec<models::BulkUpdateAdCampaignStatusRequestCampaignsInner>**](BulkUpdateAdCampaignStatusRequestCampaignsInner.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


