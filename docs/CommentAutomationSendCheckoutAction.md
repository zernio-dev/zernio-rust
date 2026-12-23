# CommentAutomationSendCheckoutAction

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**store_account_id** | **String** | Connected commerce store account ID (Shopify or WooCommerce) on the same profile. | 
**product_id** | **String** | Product ID from the connected store. | 
**variant_id** | Option<**String**> | Optional variant ID. Defaults to the product's first available variant. | [optional]
**quantity** | Option<**i32**> | Quantity to add to the checkout cart. | [optional][default to 1]
**button_label** | Option<**String**> | Checkout button label on the DM card (max 20 characters, defaults to Checkout). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


