# AnalyticsOffAccount

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | **Code** | - X_ANALYTICS_NOT_ENABLED: `xCapabilities.analytics` is off on the account. It is opt-in on usage-based billing. Turn it on with `PUT /v1/accounts/{accountId}`, or in the account's X settings in the dashboard. - X_ANALYTICS_PAUSED: it was on, and the monthly X spend cap turned it off. - PAYMENT_REQUIRED: X access is paused because billing on this account failed.  New values may be added.  (enum: X_ANALYTICS_NOT_ENABLED, X_ANALYTICS_PAUSED, PAYMENT_REQUIRED) | 
**message** | **String** | The reason in words. X_ANALYTICS_NOT_ENABLED also says how to turn it on. | 
**account_id** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


