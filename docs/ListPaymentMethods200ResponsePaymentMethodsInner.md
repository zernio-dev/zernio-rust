# ListPaymentMethods200ResponsePaymentMethodsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The payment method (`pm_...`). Pass it as `paymentMethodId` to `POST /v1/balance/top-ups`. | 
**brand** | **String** | Card brand, for example `visa`. `link` for a Stripe Link wallet. | 
**last4** | Option<**String**> |  | 
**exp_month** | Option<**i32**> |  | 
**exp_year** | Option<**i32**> |  | 
**link_email** | Option<**String**> | The email of a Stripe Link wallet. Absent or null for a card. | [optional]
**is_default** | **bool** | The card charged when no `paymentMethodId` is given. | 
**payer_wallet** | Option<**bool**> | True for the card on the payer's own wallet that pays a workspace paid from it. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


