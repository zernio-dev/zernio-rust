# GetAdPreviews200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_id** | Option<**String**> |  | [optional]
**platform** | Option<**String**> | The ad's platform: facebook, instagram, linkedin, pinterest or twitter (X). | [optional]
**synced** | Option<**bool**> | False when the ad was read live from Meta because it is not in Zernio's store (request made with `accountId`). | [optional]
**previews** | Option<[**Vec<models::GetAdPreviews200ResponsePreviewsInner>**](GetAdPreviews200ResponsePreviewsInner.md)> | One entry per Meta format or LinkedIn placement, one entry on Pinterest and X. Empty when the ad has no Pin or post to preview. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


