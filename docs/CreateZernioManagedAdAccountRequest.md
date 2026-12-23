# CreateZernioManagedAdAccountRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | Optional: the profile to open the account in. Defaults to the business's linked profile, or creates one for the enrollment when missing. | [optional]
**time_zone** | Option<**String**> | Optional: IANA time zone of the account, for example `Europe/Madrid`. Derived from the business's country and registered address when omitted. | [optional]
**currency** | Option<**Currency**> | ISO 4217 account currency (`USD`, `EUR`, or `GBP`). Immutable after creation. `EUR` and `GBP` require multi-currency enablement on the workspace and settle against your USD balance at 0% pass-through daily ECB reference rates. (enum: USD, EUR, GBP) | [optional][default to Usd]
**enrollment_id** | Option<**String**> | The business the account is for: the `id` of one of the workspace's applications (`GET /v1/ads/managed/enrollment`, `enrollments`). Optional when it can be resolved from the workspace, `profileId`, `website` or `customerLegalName`. | [optional]
**website** | Option<**String**> | Optional: resolves the business by website domain when `enrollmentId` is omitted. | [optional]
**customer_legal_name** | Option<**String**> | The legal name of the business the ads are for. Without `enrollmentId`, it picks the business whose legal name matches exactly (case, punctuation and legal suffix aside). Required before the workspace has applied. | [optional]
**name** | Option<**String**> | The account's name. | [optional]
**end_advertiser_id** | Option<**String**> | Meta: the numeric id of your Facebook Page the ads are for. | [optional]
**dsa_payor** | Option<**String**> | Meta: who pays for the ads, as the EU Digital Services Act asks. | [optional]
**alert_email** | Option<**String**> | Where account alerts are emailed. Defaults to the workspace billing email when omitted. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


