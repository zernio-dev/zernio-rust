# WebhookPayloadManagedAdsVerification

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | Option<**State**> |  (enum: action_needed, in_review, verified, failed) | [optional]
**action** | Option<**Action**> |  (enum: verify_with_google, upload_documents, ) | [optional]
**action_url** | Option<**String**> | Where the end business acts: Google's verification link, or the Zernio dashboard page to upload documents. | [optional]
**documents** | Option<**Vec<Documents>**> |  (enum: registration_document, representative_id) | [optional]
**deadline** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


