# GetAdBudget200ResponseAdBudgetEnrollment

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**Status**> | `approved` when the checks passed, `pending` while Zernio reviews it, or `rejected` with `reason`. `awaiting_email_verification` is a legacy status only; no email verification code is sent or required. (enum: awaiting_email_verification, pending, approved, rejected) | [optional]
**reason** | Option<**String**> |  | [optional]
**legal_name** | Option<**String**> |  | [optional]
**fee_accepted_at** | Option<**String**> |  | [optional]
**review** | Option<**Review**> | While `pending`: `automatic` while the automatic check decides it (usually a few minutes), `person` once a person at Zernio reviews it (usually within a business day). Null once decided. (enum: automatic, person, ) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


