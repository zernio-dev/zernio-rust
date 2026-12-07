# StartCreatorPayoutsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **Action** |  (enum: onboard) | 
**country** | Option<**String**> | ISO 3166-1 alpha-2 country the creator lives in. Required on the first call. | [optional]
**return_url** | Option<**String**> | Where to send the creator after Stripe: a URL on one of the campaign's `creatorReturnOrigins`, which gets `zernio_payouts=complete` (details submitted) or `zernio_payouts=pending`. Stripe itself returns to Zernio first, which renews an expired link and checks the origin again. Any other URL answers 400 `invalid_field_value` (`param: returnUrl`). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


