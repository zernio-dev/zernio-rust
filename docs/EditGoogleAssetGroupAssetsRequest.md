# EditGoogleAssetGroupAssetsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**link** | Option<[**Vec<models::GoogleAssetGroupAssetLink>**](GoogleAssetGroupAssetLink.md)> |  | [optional]
**unlink** | Option<[**Vec<models::GoogleAssetGroupAssetUnlink>**](GoogleAssetGroupAssetUnlink.md)> |  | [optional]
**validate_only** | Option<**bool**> |  | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


