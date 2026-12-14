# WebhookPayloadCommerceOrderResource

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | Option<**Type**> |  (enum: order) | [optional]
**id** | Option<**String**> | Platform-native order id. | [optional]
**status** | Option<[**models::CommerceOrderStatus**](CommerceOrderStatus.md)> | Zernio order status at the time of the change. Null on commerce.order.refunded from Shopify, and on WooCommerce refunds. | [optional]
**platform_status** | Option<**String**> | Raw platform status, e.g. UNFULFILLED on Shopify or processing on WooCommerce. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


