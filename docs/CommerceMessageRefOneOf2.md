# CommerceMessageRefOneOf2

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** |  (enum: checkout) | 
**store_account_id** | **String** | Connected commerce store account ID (Shopify or WooCommerce). | 
**cart_id** | Option<**String**> | Cart ID to convert into a checkout when checkoutUrl is not already provided. | [optional]
**checkout_id** | Option<**String**> | Optional checkout identifier from the store. | [optional]
**checkout_url** | Option<**String**> | Direct checkout or continue URL returned by the store. Sent verbatim, never rewritten or wrapped. | [optional]
**title** | Option<**String**> | Optional card headline (max 80 characters). | [optional]
**subtitle** | Option<**String**> | Optional card subtitle or total summary (max 80 characters). | [optional]
**image_url** | Option<**String**> | Optional product or checkout header image URL. | [optional]
**cta_label** | Option<**String**> | Button label shown on the card (max 20 characters). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


