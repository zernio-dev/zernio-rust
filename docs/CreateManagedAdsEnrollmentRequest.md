# CreateManagedAdsEnrollmentRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**entity_type** | Option<**EntityType**> | Optional: inferred from `legalName` and `contactName` when omitted (`business` by default). (enum: business, individual) | [optional]
**profile_id** | Option<**String**> | A profile of the workspace to link the business to (404 when it is not one). | [optional]
**legal_name** | **String** | The business's registered name, or the person's full legal name with `entityType: individual`. | 
**website** | **String** | The business's website (http or https). | 
**industry** | Option<**Industry**> | Optional: inferred from the website when omitted. Network-certified verticals (`crypto`, `gambling`, `finance`, `health`) require Meta or Google advertiser certification before ad launch. (enum: ecommerce, software, agency, professional_services, education, hospitality, local_services, media, real_estate, nonprofit, other, crypto, gambling, finance, health, weight_loss, political, dating, adult, weapons, tobacco) | [optional]
**vat_id** | Option<**String**> | Optional VAT ID, EIN or national tax ID. Add it later with `PATCH /v2/ads/managed-businesses/{enrollmentId}`, even after approval. If Google asks and we cannot retrieve the document without it, send the number or a registration document by the deadline when Google provides one (usually about 30 days). | [optional]
**country** | Option<**String**> | Optional: two-letter country code of the business. Derived from `vatId` prefix, address, website ccTLD or workspace billing when omitted. | [optional]
**currency** | Option<**Currency**> | Only USD for now (the default). (enum: USD) | [optional]
**contact_name** | Option<**String**> | Optional: defaults to the workspace owner's name when omitted. | [optional]
**contact_email** | Option<**String**> | Optional: defaults to the platform workspace's own email when omitted. | [optional]
**contact_phone** | Option<**String**> | Deprecated: optional and ignored. Phone numbers are not collected for enrollment. | [optional]
**registered_address** | Option<**String**> | Optional: registered address. Defaults to the workspace's billing address. | [optional]
**registration_document_key** | Option<**String**> | Deprecated: optional. Documents are requested later via PATCH only if Google advertiser verification asks. | [optional]
**brand_name** | Option<**String**> | The brand or trading name the ads and the website show, when it differs from the legal name. | [optional]
**applying_for** | Option<**ApplyingFor**> | `own` for your own business, `client` when you apply for a client's business (an agency or platform). (enum: own, client) | [optional]
**client_note** | Option<**String**> | Optional: note on how an agency or platform works with the client (never required). | [optional]
**accept_fee** | Option<**bool**> | Deprecated: optional and ignored. Consent to pass-through ad spend billing is implied under the Terms of Service. | [optional]
**switch_billing** | Option<**bool**> | True to switch a per-seat workspace to usage-based billing in the same request. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


