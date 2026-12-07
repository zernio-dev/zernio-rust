# GetAdSpendStatement200ResponseAccountsInnerDaysInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**day** | [**String**](String.md) | The account's local day the charge is for. | 
**spend_cents** | **i32** |  | 
**fee_cents** | **i32** |  | 
**r#final** | **bool** | True once the charge will not move; false while a true-up may still adjust it. | 
**held_spend_cents** | Option<**i32**> | Google: cost Google served that day above what it bills (past twice the daily budget, or the month's limit). Google covers it, so it is never charged to your balance. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


