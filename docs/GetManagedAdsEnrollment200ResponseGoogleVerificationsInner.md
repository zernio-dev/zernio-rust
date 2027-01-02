# GetManagedAdsEnrollment200ResponseGoogleVerificationsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**managed_ad_account_id** | **String** |  | 
**enrollment_id** | Option<**String**> | The business the account was opened for: Google verifies that business. | [optional]
**name** | **String** |  | 
**platform_ad_account_id** | Option<**String**> | The Google Ads customer id. | 
**display** | **Display** | `handled`: Zernio completes the verification, nothing for you to do unless `missingDetails` lists something. `documents_needed`: upload what `needs` lists. `verify_with_google`: verify at Google, at `link`, which Zernio shared (usually for an individual applicant). (enum: handled, documents_needed, verify_with_google) | 
**verified** | Option<**bool**> | With `handled`: whether Google verified the advertiser. | [optional]
**stage** | Option<**Stage**> | With `handled`: `not_asked` while Google has not asked for verification, `in_progress` once it has, `verified` once Google confirmed the advertiser. (enum: not_asked, in_progress, verified) | [optional]
**missing_details** | Option<**Vec<MissingDetails>**> | With `handled`: what the application still lacks for Google to verify the business. Send it with `PATCH /v1/ads/managed/enrollment`, as `registeredAddress` and `registrationDocumentKey`. Absent when nothing is missing. (enum: registered_address, registration_document) | [optional]
**link** | Option<**String**> | With `verify_with_google`: Google's verification page. | [optional]
**needs** | Option<**Vec<Needs>**> | With `documents_needed`: the documents still missing. (enum: representative_id, registration_document) | [optional]
**deadline** | Option<**String**> | Google's deadline while the verification is not finished. Null when there is none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


