# SalesSettings

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**_id** | **String** | Zernio account ID of the billing connection (Paddle, Whop or Chargebee). | 
**platform** | **Platform** |  (enum: paddle, whopads, chargebee) | 
**forward_sales** | **bool** | Whether the account's sales go to the profile's forwarding rules. | 
**forward_sales_since** | Option<**String**> | When forwarding was turned on. Only sales paid from then on are sent; null while it is off. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


