# StartCreatorConnectRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | **String** | One of the campaign's platforms, for example tiktok. | 
**window_url** | Option<**String**> | The Zernio connect window the participant page opened (`/connect/complete` with its `window` id). Any other URL answers 400 `invalid_field_value`. | [optional]
**return_url** | Option<**String**> | Where to send the creator when the connect is done: a URL on one of the campaign's `creatorReturnOrigins`. Any other URL, or both `returnUrl` and `windowUrl`, answers 400 `invalid_field_value` (`param: returnUrl`). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


