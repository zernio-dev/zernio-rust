# CreateManagedAdsEnrollmentRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**entity_type** | Option<**EntityType**> | Who applies: a `business`, or an `individual` (a sole trader, for example). (enum: business, individual) | [optional][default to Business]
**profile_id** | Option<**String**> | A profile of the workspace to link the business to (404 when it is not one). | [optional]
**legal_name** | **String** | The business's registered name, or the person's full legal name with `entityType: individual`. | 
**website** | **String** | The business's website (http or https). | 
**industry** | **Industry** | The business's industry. `crypto`, `gambling`, `finance`, `health`, `weight_loss`, `political`, `dating`, `adult`, `weapons` and `tobacco` are refused (400): Meta and Google restrict them. (enum: ecommerce, software, agency, professional_services, education, hospitality, local_services, media, real_estate, nonprofit, other, crypto, gambling, finance, health, weight_loss, political, dating, adult, weapons, tobacco) | 
**vat_id** | Option<**String**> | An EU VAT number (checked with VIES), or the business's tax id elsewhere. Required of a business; optional with `entityType: individual`, where an application without it waits for review. | [optional]
**country** | **String** | Two-letter country code of the business. | 
**currency** | Option<**Currency**> | Only USD for now (the default). (enum: USD) | [optional]
**contact_name** | **String** |  | 
**contact_email** | **String** | An address on the website's domain. A code to confirm it is emailed to it. | 
**contact_phone** | Option<**String**> |  | [optional]
**registered_address** | Option<**String**> | The registered address. Defaults to the workspace's billing address. | [optional]
**registration_document_key** | Option<**String**> | A business only: the `documentKey` of its company registration document, uploaded with `POST /v1/ads/managed/enrollment/document`. A document of another kind, or issued in another country than `country`, is refused (400) unless it could not be read clearly. | [optional]
**brand_name** | Option<**String**> | The brand or trading name the ads and the website show, when it differs from the legal name. | [optional]
**applying_for** | Option<**ApplyingFor**> | `own` for your own business, `client` when you apply for a client's business (an agency or freelancer). (enum: own, client) | [optional]
**client_note** | Option<**String**> | Required with `applyingFor: client`: how you work with that client, in a sentence. | [optional]
**accept_fee** | **bool** | Must be true to confirm that ad spend is charged to your balance at the amount the ad platforms bill. | 
**switch_billing** | Option<**bool**> | True to switch a per-seat workspace to usage-based billing in the same request. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


