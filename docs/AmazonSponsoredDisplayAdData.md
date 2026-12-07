# AmazonSponsoredDisplayAdData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_product** | **AdProduct** |  (enum: SPONSORED_DISPLAY) | 
**tactic** | Option<**Tactic**> | Required for a new campaign. T00020 targets products and categories; T00030 also targets audiences (views, purchases, audience). (enum: T00020, T00030) | [optional]
**portfolio_id** | Option<**String**> |  | [optional]
**asins** | Option<**Vec<String>**> | Vendor profiles: the ASINs to advertise, one product ad each. | [optional]
**skus** | Option<**Vec<String>**> | Seller profiles: the SKUs to advertise, one product ad each. Sending the identifier the profile does not use returns a 400. | [optional]
**default_bid** | Option<**f64**> | US: 0.02 to 1000 per click, 1 to 1000 per thousand viewable impressions (goal awareness). | [optional]
**targets** | Option<[**Vec<models::AmazonSponsoredDisplayAdDataAllOfTargets>**](AmazonSponsoredDisplayAdDataAllOfTargets.md)> | Required for a new ad group. Each entry is one Amazon targeting clause, in Amazon's own shape:  - Contextual: `{ type: similarProduct }`, `{ type: asinSameAs, value: B0... }`, `{ type: asinCategorySameAs, value: \"12345\" }` with optional brand, price or rating refinements in the same expression, `{ type: contentCategorySameAs, value: \"amzn1.iab-content.325\" }`. - Audiences (tactic T00030 only): `{ type: views | purchases, value: [{ type: exactProduct | similarProduct | relatedProduct | asinCategorySameAs ... }, { type: lookback, value: \"30\" }] }`, or `{ type: audience, value: [{ type: audienceSameAs, value: \"<audience id>\" }] }` for in-market and lifestyle audiences.  | [optional]
**negative_targets** | Option<[**Vec<models::AmazonSponsoredBrandsAdDataAllOfNegativeProductTargets>**](AmazonSponsoredBrandsAdDataAllOfNegativeProductTargets.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


