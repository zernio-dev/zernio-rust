# AdjustConversionsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount ID. Must be a `googleads`, `impact` or `microsoftads` account. | 
**destination_id** | **String** | Conversion action resource name on Google, e.g. `customers/1234567890/conversionActions/987654321`; `<program id>:<event type id>` on Impact; `accounts/{adAccountId}/conversionGoals/{goalId}` on Microsoft Ads. | 
**adjustments** | [**Vec<models::AdjustConversionsRequestAdjustmentsInner>**](AdjustConversionsRequestAdjustmentsInner.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


