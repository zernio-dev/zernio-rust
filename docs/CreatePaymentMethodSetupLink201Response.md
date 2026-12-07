# CreatePaymentMethodSetupLink201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**url** | **String** | Stripe's page where the person saves the card. | 
**session_id** | **String** | The Stripe Checkout Session (`cs_...`). Read where it stands with `GET /v1/billing/payment-methods/setup-link/{sessionId}`. | 
**expires_at** | **String** | When the link stops working. | 
**make_default** | **bool** | Whether the saved card will become the default card. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


