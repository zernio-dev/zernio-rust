# UpdateAdKeywordRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**status** | Option<**Status**> |  (enum: active, paused) | [optional]
**cpc_bid** | Option<**f64**> | Max CPC bid for this keyword, in the ad account currency. Takes effect only under Manual CPC bidding. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


