# GetAdSpendStatement200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**currency** | **Currency** |  (enum: usd, eur) | 
**from** | **String** |  | 
**to** | **String** |  | 
**fee_bps** | **i32** | The Zernio fee on media spend, in basis points. Current managed ad spend has no platform fee. | 
**spend_cents** | **i32** | Media spend charged in the period. | 
**fee_cents** | **i32** | Zernio fee charged in the period. | 
**accounts** | [**Vec<models::GetAdSpendStatement200ResponseAccountsInner>**](GetAdSpendStatement200ResponseAccountsInner.md) |  | 
**businesses** | [**Vec<models::GetAdSpendStatement200ResponseBusinessesInner>**](GetAdSpendStatement200ResponseBusinessesInner.md) | The same charges added up per business (application): one balance pays for every business of the workspace. | 
**owed_currency** | Option<**OwedCurrency**> | Only with `currency: usd`. (enum: usd) | [optional]
**owed_cents** | Option<**i32**> | Only with `currency: usd`: what the balance is below zero now. | [optional]
**owed_explanation** | Option<**String**> | Only with `currency: usd`: the sentence to show while something is owed. | [optional]
**pagination** | Option<[**models::GetManagedAdsEnrollment200ResponsePagination**](GetManagedAdsEnrollment200ResponsePagination.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


