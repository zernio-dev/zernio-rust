# CreatePaymentMethodSetupLinkRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**make_default** | Option<**bool**> | Make the new card the default one. False keeps the current default and saves the new card as a backup. | [optional][default to true]
**success_url** | Option<**String**> | HTTPS URL where Stripe sends the person after saving a card. Defaults to the Zernio Billing page. Supports Stripe's `{CHECKOUT_SESSION_ID}` placeholder. | [optional]
**cancel_url** | Option<**String**> | HTTPS URL where Stripe sends the person if they cancel without saving a card. Defaults to the Zernio Billing page. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


