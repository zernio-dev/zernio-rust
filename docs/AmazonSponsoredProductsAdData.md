# AmazonSponsoredProductsAdData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_product** | **AdProduct** |  (enum: SPONSORED_PRODUCTS) | 
**targeting_type** | Option<**TargetingType**> | Required for a new campaign. MANUAL targets keywords and productTargets; AUTO lets Amazon match searches and products (tune them with autoTargeting). Immutable. (enum: MANUAL, AUTO) | [optional]
**bidding_strategy** | Option<**BiddingStrategy**> | Dynamic bidding: LEGACY_FOR_SALES lowers bids when a sale is unlikely, AUTO_FOR_SALES raises and lowers them (up to +100%), MANUAL keeps them fixed. (enum: LEGACY_FOR_SALES, AUTO_FOR_SALES, MANUAL) | [optional][default to LegacyForSales]
**placement_bidding** | Option<[**Vec<models::AmazonSponsoredProductsCampaignDataPlacementBiddingInner>**](AmazonSponsoredProductsCampaignDataPlacementBiddingInner.md)> | Bid increase per placement, added on top of the bid (50 on a 1.00 bid gives 1.50 at the top of search). | [optional]
**portfolio_id** | Option<**String**> |  | [optional]
**asins** | Option<**Vec<String>**> | Vendor profiles: the ASINs to advertise, one product ad each. | [optional]
**skus** | Option<**Vec<String>**> | Seller profiles: the SKUs to advertise, one product ad each. Sending the identifier the profile does not use returns a 400. | [optional]
**default_bid** | Option<**f64**> | Required for a new ad group. Whole currency units; keywords and targets without their own bid use it. US: 0.02 to 1000. | [optional]
**product_targets** | Option<[**Vec<models::AmazonSponsoredProductsAdDataAllOfProductTargets>**](AmazonSponsoredProductsAdDataAllOfProductTargets.md)> | MANUAL campaigns. Each entry is one Amazon targeting clause: a product (ASIN_SAME_AS), a category (ASIN_CATEGORY_SAME_AS) optionally refined by brand, price, rating or Prime in the same expression. | [optional]
**negative_product_targets** | Option<[**Vec<models::AmazonSponsoredProductsAdDataAllOfNegativeProductTargets>**](AmazonSponsoredProductsAdDataAllOfNegativeProductTargets.md)> |  | [optional]
**auto_targeting** | Option<[**models::AmazonSponsoredProductsAdDataAllOfAutoTargeting**](AmazonSponsoredProductsAdDataAllOfAutoTargeting.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


