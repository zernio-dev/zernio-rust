# ManagedMerchantCenter

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**merchant_id** | **String** |  | 
**website_url** | **String** |  | 
**status** | **Status** | `verify_website` until the website carries the meta tag or the DNS record, `linking` while Zernio finishes the setup, `ready` once products can be advertised. (enum: verify_website, linking, ready) | 
**verification** | [**models::ManagedMerchantCenterVerification**](ManagedMerchantCenterVerification.md) |  | 
**feed_url** | **String** | Where Merchant Center reads the products. | 
**last_error** | Option<**String**> |  | 
**one_click** | Option<[**models::ManagedMerchantCenterOneClick**](ManagedMerchantCenterOneClick.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


