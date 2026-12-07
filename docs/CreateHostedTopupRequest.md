# CreateHostedTopupRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**funding_key** | **String** | One per payment attempt. Resend the same body with the same key to read where it stands. | 
**amount_cents** | **i32** | Amount to credit to your balance, in cents: $5 to $100,000. Tax is charged on top. | 
**expected_total_cents** | **i32** | The `totalCents` from `POST /v1/balance/top-ups/preview`. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


