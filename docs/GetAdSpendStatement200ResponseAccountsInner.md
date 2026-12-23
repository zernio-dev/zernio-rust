# GetAdSpendStatement200ResponseAccountsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**managed_ad_account_id** | **String** |  | 
**enrollment_id** | Option<**String**> | The business the account was opened for. | 
**spend_cents** | **i32** |  | 
**fee_cents** | **i32** |  | 
**account_currency** | Option<**String**> | Non-USD accounts only: ISO 4217 currency of the ad account (`EUR` or `GBP`). | [optional]
**native_spend_cents** | Option<**i32**> | Non-USD accounts only: total media spend in the period in the account's native currency cents. | [optional]
**days** | [**Vec<models::GetAdSpendStatement200ResponseAccountsInnerDaysInner>**](GetAdSpendStatement200ResponseAccountsInnerDaysInner.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


