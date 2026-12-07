# GetAdBudget200ResponseAdBudgetEnrollment

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**Status**> | `awaiting_email_verification` until the code emailed to the contact email is confirmed, as `GET /v1/ads/managed/enrollment` says. (enum: awaiting_email_verification, pending, approved, rejected) | [optional]
**reason** | Option<**String**> |  | [optional]
**legal_name** | Option<**String**> |  | [optional]
**fee_accepted_at** | Option<**String**> |  | [optional]
**review** | Option<**Review**> | While `pending`: `automatic` while the automatic check decides it (usually a few minutes), `person` once a person at Zernio reviews it (usually within a business day). Null once decided. (enum: automatic, person, ) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


