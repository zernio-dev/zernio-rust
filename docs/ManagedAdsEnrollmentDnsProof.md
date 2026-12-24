# ManagedAdsEnrollmentDnsProof

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**domain** | **String** | The business domain to add the TXT record to. | 
**token** | **String** | The exact DNS TXT record value to add. | 
**expires_at** | **String** | When the 72-hour verification window ends. | 
**verified_at** | Option<**String**> | When the TXT record was verified, or null while waiting. | 
**checked_at** | Option<**String**> | When Zernio last checked DNS for this record, or null before the first check. | 
**lookup_failed** | **bool** | True when the last DNS lookup hit a temporary resolver error instead of a missing record. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


