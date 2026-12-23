# CreateManagedAdsEnrollment201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enrollment** | [**models::ManagedAdsEnrollment**](ManagedAdsEnrollment.md) |  | 
**warnings** | [**Vec<models::CreateManagedAdsEnrollment201ResponseWarningsInner>**](CreateManagedAdsEnrollment201ResponseWarningsInner.md) | Applicant-fixable hints from registry, website, and contact checks. These do not independently block submission or approval. VIES-unavailable warnings do not mean the tax ID is invalid. | 
**billing_switch** | Option<[**models::CreateManagedAdsEnrollment201ResponseBillingSwitch**](CreateManagedAdsEnrollment201ResponseBillingSwitch.md)> |  | [optional]
**next_action** | Option<[**models::CreateManagedAdsEnrollment201ResponseNextAction**](CreateManagedAdsEnrollment201ResponseNextAction.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


