#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetValidation`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetValidation")] pub fn GXSetValidation(level: gxValidationLevel);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontGlyphs`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontGlyphs")] pub fn GXCountFontGlyphs(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetDefaultFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetDefaultFont")] pub fn GXGetDefaultFont() -> gxFont;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetDefaultFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetDefaultFont")] pub fn GXSetDefaultFont(fontID: gxFont) -> gxFont;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontNames`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontNames")] pub fn GXCountFontNames(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontName`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontName")] pub fn GXGetFontName(fontID: gxFont, index: i32, name: *mut gxFontName, platform: *mut gxFontPlatform, script: *mut gxFontScript, language: *mut gxFontLanguage, text: *mut u8) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewFontNameID`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewFontNameID")] pub fn GXNewFontNameID(fontID: gxFont) -> gxFontName;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontEncodings`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontEncodings")] pub fn GXCountFontEncodings(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontEncoding`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontEncoding")] pub fn GXGetFontEncoding(fontID: gxFont, index: i32, script: *mut gxFontScript, language: *mut gxFontLanguage) -> gxFontPlatform;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXApplyFontEncoding`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXApplyFontEncoding")] pub fn GXApplyFontEncoding(fontID: gxFont, index: i32, length: *mut i32, text: *const u8, count: i32, glyphs: *mut u16, was16Bit: *mut c_char) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontDescriptors`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontDescriptors")] pub fn GXCountFontDescriptors(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontDescriptor`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontDescriptor")] pub fn GXGetFontDescriptor(fontID: gxFont, index: i32, descriptorValue: *mut Fixed) -> gxFontDescriptorTag;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontDescriptor`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontDescriptor")] pub fn GXFindFontDescriptor(fontID: gxFont, descriptorTag: gxFontDescriptorTag, descriptorValue: *mut Fixed) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontVariations`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontVariations")] pub fn GXCountFontVariations(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontVariation`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontVariation")] pub fn GXGetFontVariation(theFont: gxFont, index: i32, minValue: *mut Fixed, defaultValue: *mut Fixed, maxValue: *mut Fixed, nameID: *mut gxFontName) -> gxFontVariationTag;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontVariation`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontVariation")] pub fn GXFindFontVariation(theFont: gxFont, variationTag: gxFontTableTag, minValue: *mut Fixed, defaultValue: *mut Fixed, maxValue: *mut Fixed, nameID: *mut gxFontName) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontInstances`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontInstances")] pub fn GXCountFontInstances(theFont: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontFeatures`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontFeatures")] pub fn GXCountFontFeatures(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontFeature`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontFeature")] pub fn GXGetFontFeature(fontID: gxFont, index: i32, flags: *mut gxFontFeatureFlag, settingCount: *mut i32, settings: *mut gxFontFeatureSetting, feature: *mut gxFontFeature) -> gxFontName;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontFeature`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontFeature")] pub fn GXFindFontFeature(fontID: gxFont, feature: gxFontFeature, flags: *mut gxFontFeatureFlag, settingCount: *mut i32, settings: *mut gxFontFeatureSetting, index: *mut i32) -> gxFontName;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeFont")] pub fn GXDisposeFont(fontID: gxFont);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFont")] pub fn GXGetFont(fontID: gxFont, reference: *mut gxFontStorageReference, attributes: *mut gxFontAttribute) -> gxFontStorageTag;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFont")] pub fn GXFindFont(storage: gxFontStorageTag, reference: gxFontStorageReference, attributes: *mut gxFontAttribute) -> gxFont;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontFormat`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontFormat")] pub fn GXGetFontFormat(fontID: gxFont) -> gxFontFormatTag;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountFontTables`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountFontTables")] pub fn GXCountFontTables(fontID: gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontTable`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontTable")] pub fn GXGetFontTable(fontID: gxFont, index: i32, tableData: *mut c_void, tableTag: *mut gxFontTableTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontTable`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontTable")] pub fn GXFindFontTable(fontID: gxFont, tableTag: gxFontTableTag, tableData: *mut c_void, index: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXChangedFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXChangedFont")] pub fn GXChangedFont(fontID: gxFont);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFonts`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFonts")] pub fn GXFindFonts(family: gxFont, meaning: gxFontName, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage, nameLength: i32, name: *const u8, index: i32, count: i32, fonts: *mut gxFont) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontName`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontName")] pub fn GXFindFontName(fontID: gxFont, name: gxFontName, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage, text: *mut u8, index: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetFontName`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetFontName")] pub fn GXSetFontName(fontID: gxFont, name: gxFontName, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage, nameLength: i32, text: *const u8) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDeleteFontName`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDeleteFontName")] pub fn GXDeleteFontName(fontID: gxFont, index: i32, name: gxFontName, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontEncoding`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontEncoding")] pub fn GXFindFontEncoding(fontID: gxFont, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetFontDescriptor`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetFontDescriptor")] pub fn GXSetFontDescriptor(fontID: gxFont, index: i32, descriptorTag: gxFontDescriptorTag, descriptorValue: Fixed) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDeleteFontDescriptor`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDeleteFontDescriptor")] pub fn GXDeleteFontDescriptor(fontID: gxFont, index: i32, descriptorTag: gxFontDescriptorTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontInstance`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontInstance")] pub fn GXGetFontInstance(theFont: gxFont, index: i32, variation: *mut gxFontVariation) -> gxFontName;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetFontInstance`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetFontInstance")] pub fn GXSetFontInstance(fontID: gxFont, index: i32, name: gxFontName, variation: *const gxFontVariation) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDeleteFontInstance`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDeleteFontInstance")] pub fn GXDeleteFontInstance(fontID: gxFont, index: i32, nameID: gxFontName) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewFont")] pub fn GXNewFont(storage: gxFontStorageTag, reference: gxFontStorageReference, attributes: gxFontAttribute) -> gxFont;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFlattenFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFlattenFont")] pub fn GXFlattenFont(source: gxFont, stream: *mut scalerStream, block: *mut gxSpoolBlock);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetFont`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetFont")] pub fn GXSetFont(fontID: gxFont, storage: gxFontStorageTag, reference: gxFontStorageReference, attributes: gxFontAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetFontTableParts`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetFontTableParts")] pub fn GXGetFontTableParts(fontID: gxFont, index: i32, offset: i32, length: i32, tableData: *mut c_void, tableTag: *mut gxFontTableTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFindFontTableParts`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFindFontTableParts")] pub fn GXFindFontTableParts(fontID: gxFont, tableTag: gxFontTableTag, offset: i32, length: i32, tableData: *mut c_void, index: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetFontTable`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetFontTable")] pub fn GXSetFontTable(fontID: gxFont, index: i32, tableTag: gxFontTableTag, length: i32, tableData: *const c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetFontTableParts`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetFontTableParts")] pub fn GXSetFontTableParts(fontID: gxFont, index: i32, tableTag: gxFontTableTag, offset: i32, oldLength: i32, newLength: i32, tableData: *const c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDeleteFontTable`, from the SDK's `GXFonts`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDeleteFontTable")] pub fn GXDeleteFontTable(fontID: gxFont, index: i32, tableTag: gxFontTableTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewShapeVector`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewShapeVector")] pub fn GXNewShapeVector(aType: gxShapeType, vector: *const Fixed) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetDefaultShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetDefaultShape")] pub fn GXGetDefaultShape(aType: gxShapeType) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetDefaultShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetDefaultShape")] pub fn GXSetDefaultShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewShape")] pub fn GXNewShape(aType: gxShapeType) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeShape")] pub fn GXDisposeShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeSize`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeSize")] pub fn GXGetShapeSize(source: gxShape) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToShape")] pub fn GXCopyToShape(target: gxShape, source: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyDeepToShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyDeepToShape")] pub fn GXCopyDeepToShape(target: gxShape, source: gxShape) -> gxShape;
}

/// `GXEqualShape`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualShape(one: gxShape, two: gxShape) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualShape")] fn GXEqualShape(one: gxShape, two: gxShape) -> u32; }
    let __r = GXEqualShape(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneShape")] pub fn GXCloneShape(source: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCacheShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCacheShape")] pub fn GXCacheShape(source: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeShapeCache`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeShapeCache")] pub fn GXDisposeShapeCache(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeCacheSize`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeCacheSize")] pub fn GXGetShapeCacheSize(source: gxShape) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeType`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeType")] pub fn GXGetShapeType(source: gxShape) -> gxShapeType;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeType`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeType")] pub fn GXSetShapeType(target: gxShape, newType: gxShapeType);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeGeometry`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeGeometry")] pub fn GXSetShapeGeometry(target: gxShape, geometry: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeFill`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeFill")] pub fn GXGetShapeFill(source: gxShape) -> gxShapeFill;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeFill`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeFill")] pub fn GXSetShapeFill(target: gxShape, newFill: gxShapeFill);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeStyle")] pub fn GXGetShapeStyle(source: gxShape) -> gxStyle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeStyle")] pub fn GXSetShapeStyle(target: gxShape, newStyle: gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeInk")] pub fn GXGetShapeInk(source: gxShape) -> gxInk;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeInk")] pub fn GXSetShapeInk(target: gxShape, newInk: gxInk);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeTransform")] pub fn GXGetShapeTransform(source: gxShape) -> gxTransform;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeTransform")] pub fn GXSetShapeTransform(target: gxShape, newTransform: gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeAttributes")] pub fn GXGetShapeAttributes(source: gxShape) -> gxShapeAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeAttributes")] pub fn GXSetShapeAttributes(target: gxShape, attributes: gxShapeAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXResetShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXResetShape")] pub fn GXResetShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeOwners")] pub fn GXGetShapeOwners(source: gxShape) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLockShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLockShape")] pub fn GXLockShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnlockShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnlockShape")] pub fn GXUnlockShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeStructure`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeStructure")] pub fn GXGetShapeStructure(source: gxShape, length: *mut i32) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXChangedShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXChangedShape")] pub fn GXChangedShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawShape")] pub fn GXDrawShape(source: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXHitTestShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXHitTestShape")] pub fn GXHitTestShape(target: gxShape, test: *const gxPoint, result: *mut gxHitTestInfo) -> gxShapePart;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXFlattenShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXFlattenShape")] pub fn GXFlattenShape(source: gxShape, flags: gxFlattenFlag, block: *mut gxSpoolBlock);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewStyle")] pub fn GXNewStyle() -> gxStyle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeStyle")] pub fn GXDisposeStyle(target: gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToStyle")] pub fn GXCopyToStyle(target: gxStyle, source: gxStyle) -> gxStyle;
}

/// `GXEqualStyle`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualStyle(one: gxStyle, two: gxStyle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualStyle")] fn GXEqualStyle(one: gxStyle, two: gxStyle) -> u32; }
    let __r = GXEqualStyle(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneStyle")] pub fn GXCloneStyle(source: gxStyle) -> gxStyle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXResetStyle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXResetStyle")] pub fn GXResetStyle(target: gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleOwners")] pub fn GXGetStyleOwners(source: gxStyle) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetDefaultColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetDefaultColorSet")] pub fn GXGetDefaultColorSet(pixelDepth: i32) -> gxColorSet;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetDefaultColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetDefaultColorSet")] pub fn GXSetDefaultColorSet(target: gxColorSet, pixelDepth: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeColorSet")] pub fn GXDisposeColorSet(target: gxColorSet);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToColorSet")] pub fn GXCopyToColorSet(target: gxColorSet, source: gxColorSet) -> gxColorSet;
}

/// `GXEqualColorSet`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualColorSet(one: gxColorSet, two: gxColorSet) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualColorSet")] fn GXEqualColorSet(one: gxColorSet, two: gxColorSet) -> u32; }
    let __r = GXEqualColorSet(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneColorSet")] pub fn GXCloneColorSet(source: gxColorSet) -> gxColorSet;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorSetOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorSetOwners")] pub fn GXGetColorSetOwners(source: gxColorSet) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorSet")] pub fn GXGetColorSet(source: gxColorSet, space: *mut gxColorSpace, colors: *mut gxSetColor) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetDefaultColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetDefaultColorProfile")] pub fn GXGetDefaultColorProfile() -> gxColorProfile;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewColorProfile")] pub fn GXNewColorProfile(size: i32, colorProfileData: *mut c_void) -> gxColorProfile;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeColorProfile")] pub fn GXDisposeColorProfile(target: gxColorProfile);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToColorProfile")] pub fn GXCopyToColorProfile(target: gxColorProfile, source: gxColorProfile) -> gxColorProfile;
}

/// `GXEqualColorProfile`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualColorProfile(one: gxColorProfile, two: gxColorProfile) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualColorProfile")] fn GXEqualColorProfile(one: gxColorProfile, two: gxColorProfile) -> u32; }
    let __r = GXEqualColorProfile(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneColorProfile")] pub fn GXCloneColorProfile(source: gxColorProfile) -> gxColorProfile;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorProfileOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorProfileOwners")] pub fn GXGetColorProfileOwners(source: gxColorProfile) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorProfile")] pub fn GXGetColorProfile(source: gxColorProfile, colorProfileData: *mut c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetColorProfile")] pub fn GXSetColorProfile(target: gxColorProfile, size: i32, colorProfileData: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLockColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLockColorProfile")] pub fn GXLockColorProfile(source: gxColorProfile);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnlockColorProfile`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnlockColorProfile")] pub fn GXUnlockColorProfile(source: gxColorProfile);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorProfileStructure`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorProfileStructure")] pub fn GXGetColorProfileStructure(source: gxColorProfile, length: *mut i32) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewInk")] pub fn GXNewInk() -> gxInk;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeInk")] pub fn GXDisposeInk(target: gxInk);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToInk")] pub fn GXCopyToInk(target: gxInk, source: gxInk) -> gxInk;
}

/// `GXEqualInk`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualInk(one: gxInk, two: gxInk) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualInk")] fn GXEqualInk(one: gxInk, two: gxInk) -> u32; }
    let __r = GXEqualInk(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneInk")] pub fn GXCloneInk(source: gxInk) -> gxInk;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXResetInk`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXResetInk")] pub fn GXResetInk(target: gxInk);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetInkAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetInkAttributes")] pub fn GXGetInkAttributes(source: gxInk) -> gxInkAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetInkAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetInkAttributes")] pub fn GXSetInkAttributes(target: gxInk, attributes: gxInkAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeInkAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeInkAttributes")] pub fn GXGetShapeInkAttributes(source: gxShape) -> gxInkAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeInkAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeInkAttributes")] pub fn GXSetShapeInkAttributes(target: gxShape, attributes: gxInkAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetInkOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetInkOwners")] pub fn GXGetInkOwners(source: gxInk) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetInkTransfer`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetInkTransfer")] pub fn GXGetInkTransfer(source: gxInk, data: *mut gxTransferMode) -> *mut gxTransferMode;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetInkTransfer`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetInkTransfer")] pub fn GXSetInkTransfer(target: gxInk, data: *const gxTransferMode);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeTransfer`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeTransfer")] pub fn GXGetShapeTransfer(source: gxShape, data: *mut gxTransferMode) -> *mut gxTransferMode;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeTransfer`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeTransfer")] pub fn GXSetShapeTransfer(target: gxShape, data: *const gxTransferMode);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewTransform")] pub fn GXNewTransform() -> gxTransform;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeTransform")] pub fn GXDisposeTransform(target: gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToTransform")] pub fn GXCopyToTransform(target: gxTransform, source: gxTransform) -> gxTransform;
}

/// `GXEqualTransform`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualTransform(one: gxTransform, two: gxTransform) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualTransform")] fn GXEqualTransform(one: gxTransform, two: gxTransform) -> u32; }
    let __r = GXEqualTransform(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneTransform")] pub fn GXCloneTransform(source: gxTransform) -> gxTransform;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXResetTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXResetTransform")] pub fn GXResetTransform(target: gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTransformOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTransformOwners")] pub fn GXGetTransformOwners(source: gxTransform) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTransformClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTransformClip")] pub fn GXGetTransformClip(source: gxTransform) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTransformClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTransformClip")] pub fn GXSetTransformClip(target: gxTransform, clip: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeClip")] pub fn GXGetShapeClip(source: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeClip")] pub fn GXSetShapeClip(target: gxShape, clip: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnionTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnionTransform")] pub fn GXUnionTransform(target: gxTransform, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXIntersectTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXIntersectTransform")] pub fn GXIntersectTransform(target: gxTransform, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDifferenceTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDifferenceTransform")] pub fn GXDifferenceTransform(target: gxTransform, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXReverseDifferenceTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXReverseDifferenceTransform")] pub fn GXReverseDifferenceTransform(target: gxTransform, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXExcludeTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXExcludeTransform")] pub fn GXExcludeTransform(target: gxTransform, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTransformMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTransformMapping")] pub fn GXGetTransformMapping(source: gxTransform, map: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTransformMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTransformMapping")] pub fn GXSetTransformMapping(target: gxTransform, map: *const gxMapping);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeMapping")] pub fn GXGetShapeMapping(source: gxShape, map: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeMapping")] pub fn GXSetShapeMapping(target: gxShape, map: *const gxMapping);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXMapTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXMapTransform")] pub fn GXMapTransform(target: gxTransform, map: *const gxMapping);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXMapShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXMapShape")] pub fn GXMapShape(target: gxShape, map: *const gxMapping);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTransformViewPorts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTransformViewPorts")] pub fn GXGetTransformViewPorts(source: gxTransform, list: *mut gxViewPort) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeViewPorts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeViewPorts")] pub fn GXGetShapeViewPorts(source: gxShape, list: *mut gxViewPort) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTransformHitTest`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTransformHitTest")] pub fn GXGetTransformHitTest(source: gxTransform, tolerance: *mut Fixed) -> gxShapePart;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeHitTest`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeHitTest")] pub fn GXGetShapeHitTest(source: gxShape, tolerance: *mut Fixed) -> gxShapePart;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewViewPort`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewViewPort")] pub fn GXNewViewPort(group: gxViewGroup) -> gxViewPort;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeViewPort`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeViewPort")] pub fn GXDisposeViewPort(target: gxViewPort);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToViewPort`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToViewPort")] pub fn GXCopyToViewPort(target: gxViewPort, source: gxViewPort) -> gxViewPort;
}

/// `GXEqualViewPort`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualViewPort(one: gxViewPort, two: gxViewPort) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualViewPort")] fn GXEqualViewPort(one: gxViewPort, two: gxViewPort) -> u32; }
    let __r = GXEqualViewPort(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortClip")] pub fn GXGetViewPortClip(source: gxViewPort) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortClip")] pub fn GXSetViewPortClip(target: gxViewPort, clip: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortMapping")] pub fn GXGetViewPortMapping(source: gxViewPort, map: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortMapping")] pub fn GXSetViewPortMapping(target: gxViewPort, map: *const gxMapping);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortGlobalMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortGlobalMapping")] pub fn GXGetViewPortGlobalMapping(source: gxViewPort, map: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortDither`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortDither")] pub fn GXGetViewPortDither(source: gxViewPort) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortDither`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortDither")] pub fn GXSetViewPortDither(target: gxViewPort, level: i32);
}

/// `GXGetViewPortHalftone`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXGetViewPortHalftone(source: gxViewPort, data: *mut gxHalftone) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortHalftone")] fn GXGetViewPortHalftone(source: gxViewPort, data: *mut gxHalftone) -> u32; }
    let __r = GXGetViewPortHalftone(source, data);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortHalftone`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortHalftone")] pub fn GXSetViewPortHalftone(target: gxViewPort, data: *const gxHalftone);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetHalftoneDeviceAngle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetHalftoneDeviceAngle")] pub fn GXGetHalftoneDeviceAngle(source: gxViewDevice, data: *const gxHalftone) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortParent`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortParent")] pub fn GXGetViewPortParent(source: gxViewPort) -> gxViewPort;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortParent`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortParent")] pub fn GXSetViewPortParent(target: gxViewPort, parent: gxViewPort);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortChildren`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortChildren")] pub fn GXGetViewPortChildren(source: gxViewPort, list: *mut gxViewPort) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortViewGroup`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortViewGroup")] pub fn GXGetViewPortViewGroup(source: gxViewPort) -> gxViewGroup;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortViewGroup`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortViewGroup")] pub fn GXSetViewPortViewGroup(target: gxViewPort, group: gxViewGroup);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortAttributes")] pub fn GXGetViewPortAttributes(source: gxViewPort) -> gxPortAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortAttributes")] pub fn GXSetViewPortAttributes(target: gxViewPort, attributes: gxPortAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortViewDevices`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortViewDevices")] pub fn GXGetViewPortViewDevices(source: gxViewPort, list: *mut gxViewDevice) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeGlobalViewPorts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeGlobalViewPorts")] pub fn GXGetShapeGlobalViewPorts(source: gxShape, list: *mut gxViewPort) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeLocalBounds`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeLocalBounds")] pub fn GXGetShapeLocalBounds(source: gxShape, bounds: *mut gxRectangle) -> *mut gxRectangle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewViewDevice`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewViewDevice")] pub fn GXNewViewDevice(group: gxViewGroup, bitmapShape: gxShape) -> gxViewDevice;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeViewDevice`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeViewDevice")] pub fn GXDisposeViewDevice(target: gxViewDevice);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToViewDevice`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToViewDevice")] pub fn GXCopyToViewDevice(target: gxViewDevice, source: gxViewDevice) -> gxViewDevice;
}

/// `GXEqualViewDevice`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualViewDevice(one: gxViewDevice, two: gxViewDevice) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualViewDevice")] fn GXEqualViewDevice(one: gxViewDevice, two: gxViewDevice) -> u32; }
    let __r = GXEqualViewDevice(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceClip")] pub fn GXGetViewDeviceClip(source: gxViewDevice) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewDeviceClip`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewDeviceClip")] pub fn GXSetViewDeviceClip(target: gxViewDevice, clip: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceMapping")] pub fn GXGetViewDeviceMapping(source: gxViewDevice, map: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewDeviceMapping`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewDeviceMapping")] pub fn GXSetViewDeviceMapping(target: gxViewDevice, map: *const gxMapping);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceBitmap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceBitmap")] pub fn GXGetViewDeviceBitmap(source: gxViewDevice) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewDeviceBitmap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewDeviceBitmap")] pub fn GXSetViewDeviceBitmap(target: gxViewDevice, bitmapShape: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceViewGroup`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceViewGroup")] pub fn GXGetViewDeviceViewGroup(source: gxViewDevice) -> gxViewGroup;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewDeviceViewGroup`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewDeviceViewGroup")] pub fn GXSetViewDeviceViewGroup(target: gxViewDevice, group: gxViewGroup);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceAttributes")] pub fn GXGetViewDeviceAttributes(source: gxViewDevice) -> gxDeviceAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewDeviceAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewDeviceAttributes")] pub fn GXSetViewDeviceAttributes(target: gxViewDevice, attributes: gxDeviceAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewViewGroup`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewViewGroup")] pub fn GXNewViewGroup() -> gxViewGroup;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeViewGroup`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeViewGroup")] pub fn GXDisposeViewGroup(target: gxViewGroup);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewGroupViewPorts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewGroupViewPorts")] pub fn GXGetViewGroupViewPorts(source: gxViewGroup, list: *mut gxViewPort) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewGroupViewDevices`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewGroupViewDevices")] pub fn GXGetViewGroupViewDevices(source: gxViewGroup, list: *mut gxViewDevice) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeTag")] pub fn GXDisposeTag(target: gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCopyToTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCopyToTag")] pub fn GXCopyToTag(target: gxTag, source: gxTag) -> gxTag;
}

/// `GXEqualTag`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXEqualTag(one: gxTag, two: gxTag) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEqualTag")] fn GXEqualTag(one: gxTag, two: gxTag) -> u32; }
    let __r = GXEqualTag(one, two);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCloneTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCloneTag")] pub fn GXCloneTag(source: gxTag) -> gxTag;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTag")] pub fn GXGetTag(source: gxTag, tagType: *mut i32, data: *mut c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTagOwners`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTagOwners")] pub fn GXGetTagOwners(source: gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLockTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLockTag")] pub fn GXLockTag(target: gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnlockTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnlockTag")] pub fn GXUnlockTag(target: gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTagStructure`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTagStructure")] pub fn GXGetTagStructure(source: gxTag, length: *mut i32) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewPoint`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewPoint")] pub fn GXNewPoint(data: *const gxPoint) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewLine`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewLine")] pub fn GXNewLine(data: *const gxLine) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewCurve`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewCurve")] pub fn GXNewCurve(data: *const gxCurve) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewRectangle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewRectangle")] pub fn GXNewRectangle(data: *const gxRectangle) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewPolygons`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewPolygons")] pub fn GXNewPolygons(data: *const gxPolygons) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewPaths`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewPaths")] pub fn GXNewPaths(data: *const gxPaths) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeVector`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeVector")] pub fn GXSetShapeVector(target: gxShape, vector: *const Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPoint`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPoint")] pub fn GXGetPoint(source: gxShape, data: *mut gxPoint) -> *mut gxPoint;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPoint`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPoint")] pub fn GXSetPoint(target: gxShape, data: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLine`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLine")] pub fn GXGetLine(source: gxShape, data: *mut gxLine) -> *mut gxLine;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetLine`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetLine")] pub fn GXSetLine(target: gxShape, data: *const gxLine);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetCurve`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetCurve")] pub fn GXGetCurve(source: gxShape, data: *mut gxCurve) -> *mut gxCurve;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetCurve`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetCurve")] pub fn GXSetCurve(target: gxShape, data: *const gxCurve);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetRectangle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetRectangle")] pub fn GXGetRectangle(source: gxShape, data: *mut gxRectangle) -> *mut gxRectangle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetRectangle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetRectangle")] pub fn GXSetRectangle(target: gxShape, data: *const gxRectangle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPolygons`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPolygons")] pub fn GXGetPolygons(source: gxShape, data: *mut gxPolygons) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPolygons`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPolygons")] pub fn GXSetPolygons(target: gxShape, data: *const gxPolygons);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPaths`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPaths")] pub fn GXGetPaths(source: gxShape, data: *mut gxPaths) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPaths`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPaths")] pub fn GXSetPaths(target: gxShape, data: *const gxPaths);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountShapeContours`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountShapeContours")] pub fn GXCountShapeContours(source: gxShape) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCountShapePoints`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCountShapePoints")] pub fn GXCountShapePoints(source: gxShape, contour: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawPoint`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawPoint")] pub fn GXDrawPoint(data: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawLine`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawLine")] pub fn GXDrawLine(data: *const gxLine);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawCurve`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawCurve")] pub fn GXDrawCurve(data: *const gxCurve);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawRectangle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawRectangle")] pub fn GXDrawRectangle(data: *const gxRectangle, fill: gxShapeFill);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawPolygons`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawPolygons")] pub fn GXDrawPolygons(data: *const gxPolygons, fill: gxShapeFill);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawPaths`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawPaths")] pub fn GXDrawPaths(data: *const gxPaths, fill: gxShapeFill);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleAttributes")] pub fn GXGetStyleAttributes(source: gxStyle) -> gxStyleAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleAttributes")] pub fn GXSetStyleAttributes(target: gxStyle, attributes: gxStyleAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeStyleAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeStyleAttributes")] pub fn GXGetShapeStyleAttributes(source: gxShape) -> gxStyleAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeStyleAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeStyleAttributes")] pub fn GXSetShapeStyleAttributes(target: gxShape, attributes: gxStyleAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleCurveError`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleCurveError")] pub fn GXGetStyleCurveError(source: gxStyle) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleCurveError`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleCurveError")] pub fn GXSetStyleCurveError(target: gxStyle, error: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeCurveError`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeCurveError")] pub fn GXGetShapeCurveError(source: gxShape) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeCurveError`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeCurveError")] pub fn GXSetShapeCurveError(target: gxShape, error: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStylePen`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStylePen")] pub fn GXGetStylePen(source: gxStyle) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStylePen`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStylePen")] pub fn GXSetStylePen(target: gxStyle, pen: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapePen`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapePen")] pub fn GXGetShapePen(source: gxShape) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapePen`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapePen")] pub fn GXSetShapePen(target: gxShape, pen: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleCap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleCap")] pub fn GXGetStyleCap(source: gxStyle, cap: *mut gxCapRecord) -> *mut gxCapRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleCap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleCap")] pub fn GXSetStyleCap(target: gxStyle, cap: *const gxCapRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeCap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeCap")] pub fn GXGetShapeCap(source: gxShape, cap: *mut gxCapRecord) -> *mut gxCapRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeCap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeCap")] pub fn GXSetShapeCap(target: gxShape, cap: *const gxCapRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleJoin`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleJoin")] pub fn GXGetStyleJoin(source: gxStyle, join: *mut gxJoinRecord) -> *mut gxJoinRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleJoin`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleJoin")] pub fn GXSetStyleJoin(target: gxStyle, join: *const gxJoinRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeJoin`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeJoin")] pub fn GXGetShapeJoin(source: gxShape, join: *mut gxJoinRecord) -> *mut gxJoinRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeJoin`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeJoin")] pub fn GXSetShapeJoin(target: gxShape, join: *const gxJoinRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleDash`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleDash")] pub fn GXGetStyleDash(source: gxStyle, dash: *mut gxDashRecord) -> *mut gxDashRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleDash`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleDash")] pub fn GXSetStyleDash(target: gxStyle, dash: *const gxDashRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDash`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDash")] pub fn GXGetShapeDash(source: gxShape, dash: *mut gxDashRecord) -> *mut gxDashRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeDash`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeDash")] pub fn GXSetShapeDash(target: gxShape, dash: *const gxDashRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDashPositions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDashPositions")] pub fn GXGetShapeDashPositions(source: gxShape, dashMappings: *mut gxMapping) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStylePattern`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStylePattern")] pub fn GXGetStylePattern(source: gxStyle, pattern: *mut gxPatternRecord) -> *mut gxPatternRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStylePattern`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStylePattern")] pub fn GXSetStylePattern(target: gxStyle, pattern: *const gxPatternRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapePattern`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapePattern")] pub fn GXGetShapePattern(source: gxShape, pattern: *mut gxPatternRecord) -> *mut gxPatternRecord;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapePattern`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapePattern")] pub fn GXSetShapePattern(target: gxShape, pattern: *const gxPatternRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapePatternPositions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapePatternPositions")] pub fn GXGetShapePatternPositions(source: gxShape, positions: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDirection`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDirection")] pub fn GXGetShapeDirection(source: gxShape, contour: i32) -> gxContourDirection;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXReverseShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXReverseShape")] pub fn GXReverseShape(target: gxShape, contour: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXBreakShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXBreakShape")] pub fn GXBreakShape(target: gxShape, index: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXReduceShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXReduceShape")] pub fn GXReduceShape(target: gxShape, contour: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSimplifyShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSimplifyShape")] pub fn GXSimplifyShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXPrimitiveShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXPrimitiveShape")] pub fn GXPrimitiveShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeLength`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeLength")] pub fn GXGetShapeLength(source: gxShape, index: i32, length: *mut wide) -> *mut wide;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeCenter`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeCenter")] pub fn GXGetShapeCenter(source: gxShape, index: i32, center: *mut gxPoint) -> *mut gxPoint;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeArea`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeArea")] pub fn GXGetShapeArea(source: gxShape, index: i32, area: *mut wide) -> *mut wide;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeBounds`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeBounds")] pub fn GXGetShapeBounds(source: gxShape, index: i32, bounds: *mut gxRectangle) -> *mut gxRectangle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeBounds`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeBounds")] pub fn GXSetShapeBounds(target: gxShape, newBounds: *const gxRectangle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXInsetShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXInsetShape")] pub fn GXInsetShape(target: gxShape, inset: Fixed);
}

/// `GXTouchesRectanglePoint`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXTouchesRectanglePoint(target: *const gxRectangle, test: *const gxPoint) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXTouchesRectanglePoint")] fn GXTouchesRectanglePoint(target: *const gxRectangle, test: *const gxPoint) -> u32; }
    let __r = GXTouchesRectanglePoint(target, test);
    __r as Boolean
}

/// `GXTouchesBoundsShape`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXTouchesBoundsShape(target: *const gxRectangle, test: gxShape) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXTouchesBoundsShape")] fn GXTouchesBoundsShape(target: *const gxRectangle, test: gxShape) -> u32; }
    let __r = GXTouchesBoundsShape(target, test);
    __r as Boolean
}

/// `GXTouchesShape`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXTouchesShape(target: gxShape, test: gxShape) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXTouchesShape")] fn GXTouchesShape(target: gxShape, test: gxShape) -> u32; }
    let __r = GXTouchesShape(target, test);
    __r as Boolean
}

/// `GXContainsRectangle`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXContainsRectangle(container: *const gxRectangle, test: *const gxRectangle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXContainsRectangle")] fn GXContainsRectangle(container: *const gxRectangle, test: *const gxRectangle) -> u32; }
    let __r = GXContainsRectangle(container, test);
    __r as Boolean
}

/// `GXContainsBoundsShape`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXContainsBoundsShape(container: *const gxRectangle, test: gxShape, index: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXContainsBoundsShape")] fn GXContainsBoundsShape(container: *const gxRectangle, test: gxShape, index: i32) -> u32; }
    let __r = GXContainsBoundsShape(container, test, index);
    __r as Boolean
}

/// `GXContainsShape`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXContainsShape(container: gxShape, test: gxShape) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXContainsShape")] fn GXContainsShape(container: gxShape, test: gxShape) -> u32; }
    let __r = GXContainsShape(container, test);
    __r as Boolean
}

/// `GXIntersectRectangle`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXIntersectRectangle(target: *mut gxRectangle, source: *const gxRectangle, operand: *const gxRectangle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXIntersectRectangle")] fn GXIntersectRectangle(target: *mut gxRectangle, source: *const gxRectangle, operand: *const gxRectangle) -> u32; }
    let __r = GXIntersectRectangle(target, source, operand);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnionRectangle`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnionRectangle")] pub fn GXUnionRectangle(target: *mut gxRectangle, source: *const gxRectangle, operand: *const gxRectangle) -> *mut gxRectangle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXIntersectShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXIntersectShape")] pub fn GXIntersectShape(target: gxShape, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnionShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnionShape")] pub fn GXUnionShape(target: gxShape, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDifferenceShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDifferenceShape")] pub fn GXDifferenceShape(target: gxShape, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXReverseDifferenceShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXReverseDifferenceShape")] pub fn GXReverseDifferenceShape(target: gxShape, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXExcludeShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXExcludeShape")] pub fn GXExcludeShape(target: gxShape, operand: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXInvertShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXInvertShape")] pub fn GXInvertShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewBitmap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewBitmap")] pub fn GXNewBitmap(data: *const gxBitmap, position: *const gxPoint) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetBitmap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetBitmap")] pub fn GXGetBitmap(source: gxShape, data: *mut gxBitmap, position: *mut gxPoint) -> *mut gxBitmap;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetBitmap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetBitmap")] pub fn GXSetBitmap(target: gxShape, data: *const gxBitmap, position: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetBitmapParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetBitmapParts")] pub fn GXGetBitmapParts(source: gxShape, bounds: *const gxLongRectangle) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetBitmapParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetBitmapParts")] pub fn GXSetBitmapParts(target: gxShape, bounds: *const gxRectangle, bitmapShape: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawBitmap`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawBitmap")] pub fn GXDrawBitmap(data: *const gxBitmap, position: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPicture`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPicture")] pub fn GXGetPicture(source: gxShape, shapes: *mut gxShape, styles: *mut gxStyle, inks: *mut gxInk, transforms: *mut gxTransform) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawPicture`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawPicture")] pub fn GXDrawPicture(count: i32, shapes: *const gxShape, styles: *const gxStyle, inks: *const gxInk, transforms: *const gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXHitTestPicture`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXHitTestPicture")] pub fn GXHitTestPicture(target: gxShape, test: *const gxPoint, result: *mut gxHitTestInfo, level: i32, depth: i32) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewPicture`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewPicture")] pub fn GXNewPicture(count: i32, shapes: *const gxShape, styles: *const gxStyle, inks: *const gxInk, transforms: *const gxTransform) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlyphMetrics`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlyphMetrics")] pub fn GXGetGlyphMetrics(source: gxShape, glyphOrigins: *mut gxPoint, boundingBoxes: *mut gxRectangle, sideBearings: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeTypographicBounds`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeTypographicBounds")] pub fn GXGetShapeTypographicBounds(source: gxShape, rect: *mut gxRectangle) -> *mut gxRectangle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetText`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetText")] pub fn GXGetText(source: gxShape, charCount: *mut i32, text: *mut u8, position: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlyphs`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlyphs")] pub fn GXGetGlyphs(source: gxShape, charCount: *mut i32, text: *mut u8, positions: *mut gxPoint, advance: *mut i32, tangents: *mut gxPoint, runCount: *mut i32, styleRuns: *mut INTEGER, glyphStyles: *mut gxStyle) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleFont`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleFont")] pub fn GXGetStyleFont(source: gxStyle) -> gxFont;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleFont`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleFont")] pub fn GXSetStyleFont(target: gxStyle, aFont: gxFont);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeFont`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeFont")] pub fn GXGetShapeFont(source: gxShape) -> gxFont;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeFont`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeFont")] pub fn GXSetShapeFont(target: gxShape, aFont: gxFont);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleFace`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleFace")] pub fn GXGetStyleFace(source: gxStyle, face: *mut gxTextFace) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleFace`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleFace")] pub fn GXSetStyleFace(target: gxStyle, face: *const gxTextFace);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeFace`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeFace")] pub fn GXGetShapeFace(source: gxShape, face: *mut gxTextFace) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeFace`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeFace")] pub fn GXSetShapeFace(target: gxShape, face: *const gxTextFace);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleTextSize`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleTextSize")] pub fn GXGetStyleTextSize(source: gxStyle) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleTextSize`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleTextSize")] pub fn GXSetStyleTextSize(target: gxStyle, size: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeTextSize`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeTextSize")] pub fn GXSetShapeTextSize(target: gxShape, size: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleJustification`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleJustification")] pub fn GXGetStyleJustification(source: gxStyle) -> fract;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleJustification`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleJustification")] pub fn GXSetStyleJustification(target: gxStyle, justify: fract);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeJustification`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeJustification")] pub fn GXSetShapeJustification(target: gxShape, justify: fract);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleFontVariations`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleFontVariations")] pub fn GXGetStyleFontVariations(source: gxStyle, variations: *mut gxFontVariation) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeFontVariations`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeFontVariations")] pub fn GXGetShapeFontVariations(source: gxShape, variations: *mut gxFontVariation) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleFontVariationSuite`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleFontVariationSuite")] pub fn GXGetStyleFontVariationSuite(source: gxStyle, variations: *mut gxFontVariation) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeFontVariationSuite`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeFontVariationSuite")] pub fn GXGetShapeFontVariationSuite(source: gxShape, variations: *mut gxFontVariation) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleFontMetrics`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleFontMetrics")] pub fn GXGetStyleFontMetrics(sourceStyle: gxStyle, before: *mut gxPoint, after: *mut gxPoint, caretAngle: *mut gxPoint, caretOffset: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeFontMetrics`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeFontMetrics")] pub fn GXGetShapeFontMetrics(source: gxShape, before: *mut gxPoint, after: *mut gxPoint, caretAngle: *mut gxPoint, caretOffset: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeLocalFontMetrics`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeLocalFontMetrics")] pub fn GXGetShapeLocalFontMetrics(sourceShape: gxShape, before: *mut gxPoint, after: *mut gxPoint, caretAngle: *mut gxPoint, caretOffset: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleEncoding`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleEncoding")] pub fn GXGetStyleEncoding(source: gxStyle, script: *mut gxFontScript, language: *mut gxFontLanguage) -> gxFontPlatform;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeEncoding`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeEncoding")] pub fn GXGetShapeEncoding(source: gxShape, script: *mut gxFontScript, language: *mut gxFontLanguage) -> gxFontPlatform;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleTextAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleTextAttributes")] pub fn GXGetStyleTextAttributes(source: gxStyle) -> gxTextAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleTextAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleTextAttributes")] pub fn GXSetStyleTextAttributes(target: gxStyle, attributes: gxTextAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeTextAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeTextAttributes")] pub fn GXGetShapeTextAttributes(source: gxShape) -> gxTextAttribute;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeTextAttributes`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeTextAttributes")] pub fn GXSetShapeTextAttributes(target: gxShape, attributes: gxTextAttribute);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeTextSize`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeTextSize")] pub fn GXGetShapeTextSize(source: gxShape) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeJustification`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeJustification")] pub fn GXGetShapeJustification(source: gxShape) -> fract;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleRunControls`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleRunControls")] pub fn GXGetStyleRunControls(source: gxStyle, runControls: *mut gxRunControls) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleRunControls`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleRunControls")] pub fn GXSetStyleRunControls(target: gxStyle, runControls: *const gxRunControls);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeRunControls`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeRunControls")] pub fn GXGetShapeRunControls(source: gxShape, runControls: *mut gxRunControls) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeRunControls`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeRunControls")] pub fn GXSetShapeRunControls(target: gxShape, runControls: *const gxRunControls);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleRunKerningAdjustments`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleRunKerningAdjustments")] pub fn GXGetStyleRunKerningAdjustments(source: gxStyle, kerningAdjustments: *mut gxKerningAdjustment) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeRunKerningAdjustments`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeRunKerningAdjustments")] pub fn GXGetShapeRunKerningAdjustments(source: gxShape, kerningAdjustments: *mut gxKerningAdjustment) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleRunGlyphSubstitutions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleRunGlyphSubstitutions")] pub fn GXGetStyleRunGlyphSubstitutions(source: gxStyle, glyphSubstitutions: *mut gxGlyphSubstitution) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeRunGlyphSubstitutions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeRunGlyphSubstitutions")] pub fn GXGetShapeRunGlyphSubstitutions(source: gxShape, glyphSubstitutions: *mut gxGlyphSubstitution) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleRunFeatures`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleRunFeatures")] pub fn GXGetStyleRunFeatures(source: gxStyle, runFeatures: *mut gxRunFeature) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeRunFeatures`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeRunFeatures")] pub fn GXGetShapeRunFeatures(source: gxShape, runFeatures: *mut gxRunFeature) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleRunPriorityJustOverride`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleRunPriorityJustOverride")] pub fn GXGetStyleRunPriorityJustOverride(source: gxStyle, priorityJustificationOverride: *mut gxPriorityJustificationOverride) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleRunPriorityJustOverride`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleRunPriorityJustOverride")] pub fn GXSetStyleRunPriorityJustOverride(target: gxStyle, priorityJustificationOverride: *const gxPriorityJustificationOverride);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeRunPriorityJustOverride`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeRunPriorityJustOverride")] pub fn GXGetShapeRunPriorityJustOverride(source: gxShape, priorityJustificationOverride: *mut gxPriorityJustificationOverride) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeRunPriorityJustOverride`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeRunPriorityJustOverride")] pub fn GXSetShapeRunPriorityJustOverride(target: gxShape, priorityJustificationOverride: *const gxPriorityJustificationOverride);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleRunGlyphJustOverrides`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleRunGlyphJustOverrides")] pub fn GXGetStyleRunGlyphJustOverrides(source: gxStyle, glyphJustificationOverrides: *mut gxGlyphJustificationOverride) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeRunGlyphJustOverrides`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeRunGlyphJustOverrides")] pub fn GXGetShapeRunGlyphJustOverrides(source: gxShape, glyphJustificationOverrides: *mut gxGlyphJustificationOverride) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeTags")] pub fn GXGetShapeTags(source: gxShape, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeTags")] pub fn GXSetShapeTags(target: gxShape, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnflattenShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnflattenShape")] pub fn GXUnflattenShape(block: *mut gxSpoolBlock, count: i32, portList: *const gxViewPort) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleTags")] pub fn GXGetStyleTags(source: gxStyle, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleTags")] pub fn GXSetStyleTags(target: gxStyle, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewColorSet")] pub fn GXNewColorSet(space: gxColorSpace, count: i32, colors: *const gxSetColor) -> gxColorSet;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorSetTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorSetTags")] pub fn GXGetColorSetTags(source: gxColorSet, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetColorSetTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetColorSetTags")] pub fn GXSetColorSetTags(target: gxColorSet, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetColorSet`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetColorSet")] pub fn GXSetColorSet(target: gxColorSet, space: gxColorSpace, count: i32, colors: *const gxSetColor);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorSetParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorSetParts")] pub fn GXGetColorSetParts(source: gxColorSet, index: i32, count: i32, space: *mut gxColorSpace, data: *mut gxSetColor) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetColorSetParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetColorSetParts")] pub fn GXSetColorSetParts(target: gxColorSet, index: i32, oldCount: i32, newCount: i32, data: *const gxSetColor);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetColorProfileTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetColorProfileTags")] pub fn GXGetColorProfileTags(source: gxColorProfile, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetColorProfileTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetColorProfileTags")] pub fn GXSetColorProfileTags(target: gxColorProfile, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetInkTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetInkTags")] pub fn GXGetInkTags(source: gxInk, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetInkTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetInkTags")] pub fn GXSetInkTags(target: gxInk, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTransformTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTransformTags")] pub fn GXGetTransformTags(source: gxTransform, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTransformTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTransformTags")] pub fn GXSetTransformTags(target: gxTransform, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXMoveTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXMoveTransform")] pub fn GXMoveTransform(target: gxTransform, deltaX: Fixed, deltaY: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXMoveTransformTo`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXMoveTransformTo")] pub fn GXMoveTransformTo(target: gxTransform, x: Fixed, y: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXScaleTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXScaleTransform")] pub fn GXScaleTransform(target: gxTransform, hScale: Fixed, vScale: Fixed, xOffset: Fixed, yOffset: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXRotateTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXRotateTransform")] pub fn GXRotateTransform(target: gxTransform, degrees: Fixed, xOffset: Fixed, yOffset: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSkewTransform`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSkewTransform")] pub fn GXSkewTransform(target: gxTransform, xSkew: Fixed, ySkew: Fixed, xOffset: Fixed, yOffset: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXMoveShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXMoveShape")] pub fn GXMoveShape(target: gxShape, deltaX: Fixed, deltaY: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXMoveShapeTo`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXMoveShapeTo")] pub fn GXMoveShapeTo(target: gxShape, x: Fixed, y: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXScaleShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXScaleShape")] pub fn GXScaleShape(target: gxShape, hScale: Fixed, vScale: Fixed, xOffset: Fixed, yOffset: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXRotateShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXRotateShape")] pub fn GXRotateShape(target: gxShape, degrees: Fixed, xOffset: Fixed, yOffset: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSkewShape`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSkewShape")] pub fn GXSkewShape(target: gxShape, xSkew: Fixed, ySkew: Fixed, xOffset: Fixed, yOffset: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTransformViewPorts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTransformViewPorts")] pub fn GXSetTransformViewPorts(target: gxTransform, count: i32, list: *const gxViewPort);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeViewPorts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeViewPorts")] pub fn GXSetShapeViewPorts(target: gxShape, count: i32, list: *const gxViewPort);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTransformHitTest`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTransformHitTest")] pub fn GXSetTransformHitTest(target: gxTransform, mask: gxShapePart, tolerance: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeHitTest`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeHitTest")] pub fn GXSetShapeHitTest(target: gxShape, mask: gxShapePart, tolerance: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortChildren`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortChildren")] pub fn GXSetViewPortChildren(target: gxViewPort, count: i32, list: *const gxViewPort);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortTags")] pub fn GXGetViewPortTags(source: gxViewPort, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortTags")] pub fn GXSetViewPortTags(target: gxViewPort, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceTags")] pub fn GXGetViewDeviceTags(source: gxViewDevice, tagType: i32, index: i32, count: i32, items: *mut gxTag) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewDeviceTags`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewDeviceTags")] pub fn GXSetViewDeviceTags(target: gxViewDevice, tagType: i32, index: i32, oldCount: i32, newCount: i32, items: *const gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeGlobalViewDevices`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeGlobalViewDevices")] pub fn GXGetShapeGlobalViewDevices(source: gxShape, port: gxViewPort, list: *mut gxViewDevice) -> i32;
}

/// `GXGetShapeDeviceBounds`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXGetShapeDeviceBounds(source: gxShape, port: gxViewPort, device: gxViewDevice, bounds: *mut gxRectangle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDeviceBounds")] fn GXGetShapeDeviceBounds(source: gxShape, port: gxViewPort, device: gxViewDevice, bounds: *mut gxRectangle) -> u32; }
    let __r = GXGetShapeDeviceBounds(source, port, device, bounds);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDeviceArea`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDeviceArea")] pub fn GXGetShapeDeviceArea(source: gxShape, port: gxViewPort, device: gxViewDevice) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDeviceColors`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDeviceColors")] pub fn GXGetShapeDeviceColors(source: gxShape, port: gxViewPort, device: gxViewDevice, width: *mut i32) -> gxColorSet;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXHitTestDevice`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXHitTestDevice")] pub fn GXHitTestDevice(target: gxShape, port: gxViewPort, device: gxViewDevice, test: *const gxPoint, tolerance: *const gxPoint) -> gxShape;
}

/// `GXGetShapeGlobalBounds`, from the SDK's `GXGraphics`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GXGetShapeGlobalBounds(source: gxShape, port: gxViewPort, group: gxViewGroup, bounds: *mut gxRectangle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeGlobalBounds")] fn GXGetShapeGlobalBounds(source: gxShape, port: gxViewPort, group: gxViewGroup, bounds: *mut gxRectangle) -> u32; }
    let __r = GXGetShapeGlobalBounds(source, port, group, bounds);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewTag")] pub fn GXNewTag(tagType: i32, length: i32, data: *const c_void) -> gxTag;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTag`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTag")] pub fn GXSetTag(target: gxTag, tagType: i32, length: i32, data: *const c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeIndex`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeIndex")] pub fn GXGetShapeIndex(source: gxShape, contour: i32, vector: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapePoints`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapePoints")] pub fn GXGetShapePoints(source: gxShape, index: i32, count: i32, data: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapePoints`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapePoints")] pub fn GXSetShapePoints(target: gxShape, index: i32, count: i32, data: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPolygonParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPolygonParts")] pub fn GXGetPolygonParts(source: gxShape, index: i32, count: i32, data: *mut gxPolygons) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPolygonParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPolygonParts")] pub fn GXSetPolygonParts(target: gxShape, index: i32, count: i32, data: *const gxPolygons, flags: gxEditShapeFlag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPathParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPathParts")] pub fn GXGetPathParts(source: gxShape, index: i32, count: i32, data: *mut gxPaths) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPathParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPathParts")] pub fn GXSetPathParts(target: gxShape, index: i32, count: i32, data: *const gxPaths, flags: gxEditShapeFlag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeParts")] pub fn GXGetShapeParts(source: gxShape, index: i32, count: i32, destination: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeParts")] pub fn GXSetShapeParts(target: gxShape, index: i32, count: i32, insert: gxShape, flags: gxEditShapeFlag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXShapeLengthToPoint`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXShapeLengthToPoint")] pub fn GXShapeLengthToPoint(target: gxShape, index: i32, length: Fixed, location: *mut gxPoint, tangent: *mut gxPoint) -> *mut gxPoint;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXCheckBitmapColor`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXCheckBitmapColor")] pub fn GXCheckBitmapColor(source: gxShape, area: *const gxLongRectangle, space: gxColorSpace, aSet: gxColorSet, profile: gxColorProfile) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPicture`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPicture")] pub fn GXSetPicture(target: gxShape, count: i32, shapes: *const gxShape, styles: *const gxStyle, inks: *const gxInk, transforms: *const gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetPictureParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetPictureParts")] pub fn GXGetPictureParts(source: gxShape, index: i32, count: i32, shapes: *mut gxShape, styles: *mut gxStyle, inks: *mut gxInk, transforms: *mut gxTransform) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetPictureParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetPictureParts")] pub fn GXSetPictureParts(target: gxShape, index: i32, oldCount: i32, newCount: i32, shapes: *const gxShape, styles: *const gxStyle, inks: *const gxInk, transforms: *const gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewText`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewText")] pub fn GXNewText(charCount: i32, text: *const u8, position: *const gxPoint) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawText`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawText")] pub fn GXDrawText(charCount: i32, text: *const u8, position: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetText`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetText")] pub fn GXSetText(target: gxShape, charCount: i32, text: *const u8, position: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetTextParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetTextParts")] pub fn GXGetTextParts(source: gxShape, index: i32, charCount: i32, text: *mut u8) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetTextParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetTextParts")] pub fn GXSetTextParts(target: gxShape, index: i32, oldCharCount: i32, newCharCount: i32, text: *const u8);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewGlyphs`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewGlyphs")] pub fn GXNewGlyphs(charCount: i32, text: *const u8, positions: *const gxPoint, advance: *const i32, tangents: *const gxPoint, styleRuns: *const INTEGER, glyphStyles: *const gxStyle) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawGlyphs`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawGlyphs")] pub fn GXDrawGlyphs(charCount: i32, text: *const u8, positions: *const gxPoint, advance: *const i32, tangents: *const gxPoint, styleRuns: *const INTEGER, glyphStyles: *const gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetGlyphs`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetGlyphs")] pub fn GXSetGlyphs(target: gxShape, charCount: i32, text: *const u8, positions: *const gxPoint, advance: *const i32, tangents: *const gxPoint, styleRuns: *const INTEGER, glyphStyles: *const gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlyphParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlyphParts")] pub fn GXGetGlyphParts(source: gxShape, index: i32, charCount: i32, byteLength: *mut i32, text: *mut u8, positions: *mut gxPoint, advanceBits: *mut i32, tangents: *mut gxPoint, runCount: *mut i32, styleRuns: *mut INTEGER, styles: *mut gxStyle) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetGlyphParts`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetGlyphParts")] pub fn GXSetGlyphParts(source: gxShape, index: i32, oldCharCount: i32, newCharCount: i32, text: *const u8, positions: *const gxPoint, advanceBits: *const i32, tangents: *const gxPoint, styleRuns: *const INTEGER, styles: *const gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlyphPositions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlyphPositions")] pub fn GXGetGlyphPositions(source: gxShape, index: i32, count: i32, advance: *mut i32, positions: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetGlyphPositions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetGlyphPositions")] pub fn GXSetGlyphPositions(target: gxShape, index: i32, count: i32, advance: *const i32, positions: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlyphTangents`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlyphTangents")] pub fn GXGetGlyphTangents(source: gxShape, index: i32, count: i32, tangents: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetGlyphTangents`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetGlyphTangents")] pub fn GXSetGlyphTangents(target: gxShape, index: i32, count: i32, tangents: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleFontVariations`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleFontVariations")] pub fn GXSetStyleFontVariations(target: gxStyle, count: i32, variations: *const gxFontVariation);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeFontVariations`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeFontVariations")] pub fn GXSetShapeFontVariations(target: gxShape, count: i32, variations: *const gxFontVariation);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDeviceFontMetrics`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDeviceFontMetrics")] pub fn GXGetShapeDeviceFontMetrics(sourceShape: gxShape, port: gxViewPort, device: gxViewDevice, before: *mut gxPoint, after: *mut gxPoint, caretAngle: *mut gxPoint, caretOffset: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleEncoding`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleEncoding")] pub fn GXSetStyleEncoding(target: gxStyle, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeEncoding`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeEncoding")] pub fn GXSetShapeEncoding(target: gxShape, platform: gxFontPlatform, script: gxFontScript, language: gxFontLanguage);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleRunKerningAdjustments`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleRunKerningAdjustments")] pub fn GXSetStyleRunKerningAdjustments(target: gxStyle, count: i32, kerningAdjustments: *const gxKerningAdjustment);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeRunKerningAdjustments`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeRunKerningAdjustments")] pub fn GXSetShapeRunKerningAdjustments(target: gxShape, count: i32, kerningAdjustments: *const gxKerningAdjustment);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleRunGlyphSubstitutions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleRunGlyphSubstitutions")] pub fn GXSetStyleRunGlyphSubstitutions(target: gxStyle, count: i32, glyphSubstitutions: *const gxGlyphSubstitution);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeRunGlyphSubstitutions`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeRunGlyphSubstitutions")] pub fn GXSetShapeRunGlyphSubstitutions(target: gxShape, count: i32, glyphSubstitutions: *const gxGlyphSubstitution);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleRunFeatures`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleRunFeatures")] pub fn GXSetStyleRunFeatures(target: gxStyle, count: i32, runFeatures: *const gxRunFeature);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeRunFeatures`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeRunFeatures")] pub fn GXSetShapeRunFeatures(target: gxShape, count: i32, runFeatures: *const gxRunFeature);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetStyleBaselineDeltas`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetStyleBaselineDeltas")] pub fn GXGetStyleBaselineDeltas(baseStyle: gxStyle, baseType: gxBaselineType, returnedDeltas: *mut Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetStyleRunGlyphJustOverrides`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetStyleRunGlyphJustOverrides")] pub fn GXSetStyleRunGlyphJustOverrides(target: gxStyle, count: i32, glyphJustificationOverrides: *const gxGlyphJustificationOverride);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetShapeRunGlyphJustOverrides`, from the SDK's `GXGraphics`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetShapeRunGlyphJustOverrides")] pub fn GXSetShapeRunGlyphJustOverrides(target: gxShape, count: i32, glyphJustificationOverrides: *const gxGlyphJustificationOverride);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewLayout`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewLayout")] pub fn GXNewLayout(textRunCount: i32, textRunLengths: *const INTEGER, text: *mut *const c_void, styleRunCount: i32, styleRunLengths: *const INTEGER, styles: *const gxStyle, levelRunCount: i32, levelRunLengths: *const INTEGER, levels: *const INTEGER, layoutOptions: *const gxLayoutOptions, position: *const gxPoint) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDrawLayout`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDrawLayout")] pub fn GXDrawLayout(textRunCount: i32, textRunLengths: *const INTEGER, text: *mut *const c_void, styleRunCount: i32, styleRunLengths: *const INTEGER, styles: *const gxStyle, levelRunCount: i32, levelRunLengths: *const INTEGER, levels: *const INTEGER, layoutOptions: *const gxLayoutOptions, position: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayout`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayout")] pub fn GXGetLayout(layout: gxShape, text: *mut c_void, styleRunCount: *mut i32, styleRunLengths: *mut INTEGER, styles: *mut gxStyle, levelRunCount: *mut i32, levelRunLengths: *mut INTEGER, levels: *mut INTEGER, layoutOptions: *mut gxLayoutOptions, position: *mut gxPoint) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutGlyphs`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutGlyphs")] pub fn GXGetLayoutGlyphs(layout: gxShape, glyphs: *mut gxGlyphcode, positions: *mut gxPoint, advance: *mut i32, tangents: *mut gxPoint, runCount: *mut i32, styleRuns: *mut INTEGER, glyphStyles: *mut gxStyle) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutSpan`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutSpan")] pub fn GXGetLayoutSpan(layout: gxShape, lineAscent: *mut Fixed, lineDescent: *mut Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetRightVisualOffset`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetRightVisualOffset")] pub fn GXGetRightVisualOffset(layout: gxShape, currentOffset: gxByteOffset) -> gxByteOffset;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLeftVisualOffset`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLeftVisualOffset")] pub fn GXGetLeftVisualOffset(layout: gxShape, currentOffset: gxByteOffset) -> gxByteOffset;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXHitTestLayout`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXHitTestLayout")] pub fn GXHitTestLayout(layout: gxShape, hitDown: *const gxPoint, highlightType: gxHighlightType, hitInfo: *mut gxLayoutHitInfo, hitTrackingArea: gxShape) -> gxByteOffset;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetCompoundCharacterLimits`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetCompoundCharacterLimits")] pub fn GXGetCompoundCharacterLimits(layout: gxShape, trial: gxByteOffset, minOffset: *mut gxByteOffset, maxOffset: *mut gxByteOffset, onBoundary: *mut Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetLayout`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetLayout")] pub fn GXSetLayout(layout: gxShape, textRunCount: i32, textRunLengths: *const INTEGER, text: *mut *const c_void, styleRunCount: i32, styleRunLengths: *const INTEGER, styles: *const gxStyle, levelRunCount: i32, levelRunLengths: *const INTEGER, levels: *const INTEGER, layoutOptions: *const gxLayoutOptions, position: *const gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutParts`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutParts")] pub fn GXGetLayoutParts(layout: gxShape, startOffset: gxByteOffset, endOffset: gxByteOffset, text: *mut c_void, styleRunCount: *mut INTEGER, styleRunLengths: *mut INTEGER, styles: *mut gxStyle, levelRunCount: *mut INTEGER, levelRunLengths: *mut INTEGER, levels: *mut INTEGER) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetLayoutParts`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetLayoutParts")] pub fn GXSetLayoutParts(layout: gxShape, oldStartOffset: gxByteOffset, oldEndOffset: gxByteOffset, newTextRunCount: i32, newTextRunLengths: *const INTEGER, newText: *mut *const c_void, newStyleRunCount: i32, newStyleRunLengths: *const INTEGER, newStyles: *const gxStyle, newLevelRunCount: i32, newLevelRunLengths: *const INTEGER, newLevels: *const INTEGER);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutShapeParts`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutShapeParts")] pub fn GXGetLayoutShapeParts(layout: gxShape, startOffset: gxByteOffset, endOffset: gxByteOffset, dest: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetLayoutShapeParts`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetLayoutShapeParts")] pub fn GXSetLayoutShapeParts(layout: gxShape, startOffset: gxByteOffset, endOffset: gxByteOffset, insert: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetLayoutSpan`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetLayoutSpan")] pub fn GXSetLayoutSpan(layout: gxShape, lineAscent: Fixed, lineDescent: Fixed);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutBreakOffset`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutBreakOffset")] pub fn GXGetLayoutBreakOffset(layout: gxShape, startOffset: gxByteOffset, lineWidth: Fixed, hyphenationCount: i32, hyphenationPoints: *const gxByteOffset, startIsStaked: *mut Boolean, priorStake: *mut gxByteOffset, nextStake: *mut gxByteOffset) -> gxByteOffset;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutRangeWidth`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutRangeWidth")] pub fn GXGetLayoutRangeWidth(layout: gxShape, startOffset: gxByteOffset, endOffset: gxByteOffset, supplementaryText: gxShape) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewLayoutFromRange`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewLayoutFromRange")] pub fn GXNewLayoutFromRange(layout: gxShape, startOffset: gxByteOffset, endOffset: gxByteOffset, layoutOptions: *const gxLayoutOptions, supplementaryText: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutCaret`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutCaret")] pub fn GXGetLayoutCaret(layout: gxShape, offset: gxByteOffset, highlightType: gxHighlightType, caretType: gxCaretType, caret: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetCaretAngleArea`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetCaretAngleArea")] pub fn GXGetCaretAngleArea(layout: gxShape, hitPoint: *const gxPoint, highlightType: gxHighlightType, caretArea: gxShape, returnedRise: *mut INTEGER, returnedRun: *mut INTEGER) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutHighlight`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutHighlight")] pub fn GXGetLayoutHighlight(layout: gxShape, startOffset: gxByteOffset, endOffset: gxByteOffset, highlightType: gxHighlightType, highlight: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetLayoutVisualHighlight`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetLayoutVisualHighlight")] pub fn GXGetLayoutVisualHighlight(layout: gxShape, startOffset: gxByteOffset, startLeadingEdge: i32, endOffset: gxByteOffset, endLeadingEdge: i32, highlightType: gxHighlightType, highlight: gxShape) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetOffsetGlyphs`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetOffsetGlyphs")] pub fn GXGetOffsetGlyphs(layout: gxShape, trial: gxByteOffset, leadingEdge: i32, offsetState: *mut gxLayoutOffsetState, firstGlyph: *mut u16, secondGlyph: *mut u16);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlyphOffset`, from the SDK's `GXLayout`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlyphOffset")] pub fn GXGetGlyphOffset(layout: gxShape, trial: i32, onLeftTop: i32, offset: *mut gxByteOffset, leadingEdge: *mut Boolean, wasRealCharacter: *mut Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixedMultiply`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixedMultiply")] pub fn FixedMultiply(multiplicand: Fixed, multiplier: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixedDivide`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixedDivide")] pub fn FixedDivide(dividend: Fixed, divisor: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MultiplyDivide`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MultiplyDivide")] pub fn MultiplyDivide(multiplicand: i32, multiplier: i32, divisor: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Magnitude`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Magnitude")] pub fn Magnitude(deltaX: i32, deltaY: i32) -> u32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FractSineCosine`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FractSineCosine")] pub fn FractSineCosine(degrees: Fixed, cosine: *mut fract) -> fract;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FractSquareRoot`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FractSquareRoot")] pub fn FractSquareRoot(source: fract) -> fract;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FractCubeRoot`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FractCubeRoot")] pub fn FractCubeRoot(source: fract) -> fract;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FractMultiply`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FractMultiply")] pub fn FractMultiply(multiplicand: fract, multiplier: fract) -> fract;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FractDivide`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FractDivide")] pub fn FractDivide(dividend: fract, divisor: fract) -> fract;
}

/// `WideScale`, from the SDK's `GXMath`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WideScale(source: *const wide) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideScale")] fn WideScale(source: *const wide) -> u32; }
    let __r = WideScale(source);
    __r as INTEGER
}
