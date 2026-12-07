# GetPaymentMethodSetupLink200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**session_id** | **String** |  | 
**status** | **Status** |  (enum: open, complete, expired) | 
**expires_at** | **String** |  | 
**payment_method_id** | Option<**String**> | The saved card (`pm_...`) once `status` is `complete`. | 
**verification** | [**models::GetPaymentMethodSetupLink200ResponseVerification**](GetPaymentMethodSetupLink200ResponseVerification.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


