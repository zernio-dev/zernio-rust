# GetWhatsAppPricingAnalytics200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** |  | 
**phone_number** | **String** | The number the data is scoped to, digits only. | 
**granularity** | **Granularity** |  (enum: HALF_HOUR, DAILY, MONTHLY) | 
**start** | **String** |  | 
**end** | **String** |  | 
**currency** | Option<**String**> | ISO 4217 currency every `cost` is in, from the WABA's payment method (for example USD or BRL). Null when Meta does not return it. | 
**data_points** | [**Vec<models::GetWhatsAppPricingAnalytics200ResponseDataPointsInner>**](GetWhatsAppPricingAnalytics200ResponseDataPointsInner.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


