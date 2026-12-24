# ManagedAdsEnrollment

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**status** | **Status** | `approved` when the checks passed, `pending` while Zernio reviews it, or `rejected` with `decisionReason`. `awaiting_email_verification` is a legacy status only. (enum: awaiting_email_verification, pending, approved, rejected) | 
**review** | Option<**Review**> | While pending: `automatic` (the automatic check, usually a few minutes) or `person` (a person at Zernio, usually within a business day: for example a contact email at a public provider). Null once decided. (enum: automatic, person, ) | [optional]
**entity_type** | **EntityType** | Who applied: a business, or a person (a sole trader, for example). (enum: business, individual) | 
**verifies_with_google** | Option<**bool**> | True when the applicant verifies their own identity at Google through a client link Zernio shares: an individual, or a sole trader who applied as a business. False otherwise: Zernio sets up the payments profile. | [optional]
**legal_name** | **String** |  | 
**website** | **String** |  | 
**industry** | **String** | One of the industry ids `POST /v1/ads/managed/enrollment` accepts. | 
**vat_id** | **String** | The tax id applied with: an EU VAT number, or the business's tax id elsewhere. An empty string when an individual applied without one. | 
**country** | **String** | Two-letter country code. | 
**currency** | **String** | Always `USD` for now. | 
**contact_name** | **String** |  | 
**contact_email** | Option<**String**> | Contact email for the application, defaulting to the workspace email when omitted; null when neither is available. | 
**contact_email_verified** | **bool** |  | 
**contact_email_verification_sent_at** | Option<**String**> | Legacy field; always null for new enrollments (no email verification code is sent). | 
**contact_email_verification_expires_at** | Option<**String**> | Legacy field; always null for new enrollments (no email verification code is sent). | 
**contact_phone** | Option<**String**> |  | 
**registered_address** | Option<**String**> | The registered address. Null when none was sent; the workspace's billing address stands in. | 
**registration_document_uploaded** | **bool** | Whether the company registration document is on file. | 
**representative_id_uploaded** | **bool** | Whether the photo ID of the business's authorized representative is on file. | 
**brand_name** | Option<**String**> | The brand or trading name the ads show, when it differs from the legal name. Null when not given. | [optional]
**applying_for** | Option<**ApplyingFor**> | `own`: the applicant's own business; `client`: an agency or freelancer applying for a client's business. Null on applications made before it was asked. (enum: own, client, ) | [optional]
**replace_on_suspension** | **bool** | Whether a Meta or Google account closed for inactivity should be replaced automatically. | 
**client_note** | Option<**String**> | With `applyingFor: client`: how the applicant works with that client. | [optional]
**info_request** | Option<[**models::ManagedAdsEnrollmentInfoRequest**](ManagedAdsEnrollmentInfoRequest.md)> |  | [optional]
**dns_proof** | Option<[**models::ManagedAdsEnrollmentDnsProof**](ManagedAdsEnrollmentDnsProof.md)> |  | [optional]
**fee_bps** | **i32** | The Zernio fee on media spend the applicant accepted, in basis points. Current managed ad spend has no platform fee. | 
**fee_accepted_at** | **String** |  | 
**decision_reason** | Option<**String**> | Why the application was rejected. Null otherwise. | 
**decided_at** | Option<**String**> |  | 
**created_at** | **String** |  | 
**profile_id** | Option<**String**> | The profile the business is linked to, if any. Set when the business applies (`profileId`). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


