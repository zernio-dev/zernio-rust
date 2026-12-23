# GetAdSpendStatement200ResponseAccountsInnerDaysInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**day** | [**String**](String.md) | The account's local day the charge is for. | 
**spend_cents** | **i32** |  | 
**fee_cents** | **i32** |  | 
**r#final** | **bool** | True once the charge will not move; false while a true-up may still adjust it. | 
**held_spend_cents** | Option<**i32**> | Google: spend Google served above what can be billed so far. Cost above 2x the daily budget is never charged; other excess may be charged later in the month. | [optional]
**account_currency** | Option<**String**> | Non-USD accounts only: ISO 4217 currency of the ad account (`EUR` or `GBP`). | [optional]
**native_spend_cents** | Option<**i32**> | Non-USD accounts only: cumulative day spend in the account's native currency cents. | [optional]
**fx_rate** | Option<**f64**> | Non-USD accounts only: locked daily ECB reference rate (USD per 1 unit of `accountCurrency`, 0% pass-through). | [optional]
**fx_rate_date** | Option<[**String**](String.md)> | Non-USD accounts only: ECB publication date in force on the day. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


