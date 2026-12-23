# CommerceMessageRefOneOf

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** |  (enum: product) | 
**store_account_id** | **String** | Connected commerce store account ID (Shopify or WooCommerce). | 
**product_id** | Option<**String**> | Single product ID from the connected store. Mutually exclusive with productIds. | [optional]
**product_ids** | Option<**Vec<String>**> | Up to 10 product IDs for a WhatsApp product_list or carousel, or an Instagram/Facebook link-card carousel. Mutually exclusive with productId. | [optional]
**variant_id** | Option<**String**> | Optional variant ID for single-product sends. Defaults to the first available variant. | [optional]
**quantity** | Option<**i32**> | Quantity used when creating a checkout for a single product (defaults to 1). | [optional]
**create_checkout** | Option<**bool**> | When true on a single-product send, creates a live cart and checkout and links directly to the untouched checkoutUrl. | [optional]
**header_text** | Option<**String**> | WhatsApp product_list header text (max 60 characters). | [optional]
**section_title** | Option<**String**> | WhatsApp product_list section title (max 24 characters). | [optional]
**cta_label** | Option<**String**> | Button label shown on the card (max 20 characters). | [optional]
**catalog_id** | Option<**String**> | WhatsApp only: Meta Commerce Catalog ID linked to the WABA. When omitted, Zernio matches catalogs synced from the store and linked to the WABA. | [optional]
**prefer_native_catalog** | Option<**bool**> | WhatsApp only: when true, renders a native product or product_list message when a Meta catalog is linked; set false to always render a cta_url card. | [optional][default to true]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


