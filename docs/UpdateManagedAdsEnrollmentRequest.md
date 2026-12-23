# UpdateManagedAdsEnrollmentRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enrollment_id** | Option<**String**> | Which business, when several wait (the `id` from `GET /v1/ads/managed/enrollment`, `enrollments`). Optional with one. | [optional]
**registered_address** | Option<**String**> |  | [optional]
**registration_document_key** | Option<**String**> | The `documentKey` of an uploaded company registration document. | [optional]
**representative_id_document_key** | Option<**String**> | The `documentKey` of an uploaded photo ID (passport, ID card or driving licence) of the authorized representative. | [optional]
**sector_licence_document_key** | Option<**String**> | The `documentKey` of an uploaded sector licence or network certification for regulated verticals (pharma, online gambling, financial products, political ads). Await Zernio staff approval before launching ads. | [optional]
**replace_on_suspension** | Option<**bool**> | Whether a Meta or Google account closed for inactivity should be replaced automatically. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


