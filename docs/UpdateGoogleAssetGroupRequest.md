# UpdateGoogleAssetGroupRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**name** | Option<**String**> |  | [optional]
**status** | Option<**Status**> |  (enum: ENABLED, PAUSED) | [optional]
**final_urls** | Option<**Vec<String>**> |  | [optional]
**final_mobile_urls** | Option<**Vec<String>**> |  | [optional]
**path1** | Option<**String**> |  | [optional]
**path2** | Option<**String**> |  | [optional]
**validate_only** | Option<**bool**> |  | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


