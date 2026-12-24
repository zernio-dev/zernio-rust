# InlineObject11

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**error** | **String** | Human-readable error message. | 
**r#type** | Option<**String**> | Error class. Absent with `PAYMENT_REQUIRED`. | [optional]
**code** | **Code** |  (enum: PAYMENT_REQUIRED, workspace_billing_required, insufficient_balance, usage_limit_reached, account_deletion_scheduled, platform_api_error) | 
**reason** | Option<**String**> | Only with `PAYMENT_REQUIRED`: `workspace_billing_required` when the workspace has no billing set up. | [optional]
**platform** | Option<**String**> | Only with `platform_api_error`: `twitter`. | [optional]
**billing_url** | Option<**String**> | Only with `PAYMENT_REQUIRED`: the billing page where the overdue bill is paid. | [optional]
**funding_url** | Option<**String**> | Only with `insufficient_balance`, `usage_limit_reached` and `account_deletion_scheduled`: the dashboard Billing page that adds funds. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


