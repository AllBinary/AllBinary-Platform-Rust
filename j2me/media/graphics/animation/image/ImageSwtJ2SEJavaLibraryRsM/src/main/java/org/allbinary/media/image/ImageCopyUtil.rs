//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.media.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureFactory::GameFeatureFactory;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureFactory::OpenGLFeatureFactory;
use crate::org::allbinary::graphics::opengles::OpenGLUtil::OpenGLUtil;
use crate::org::allbinary::image::opengles::OpenGLESDeviceImageTranslate::OpenGLESDeviceImageTranslate;
use crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage;
use crate::org::allbinary::image::opengles::OpenGLESImageExclusionUtil::OpenGLESImageExclusionUtil;
use crate::org::allbinary::image::opengles::OpenGLESImageProperties::OpenGLESImageProperties;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::eclipse::swt::graphics::ImageData::ImageData;
use crate::org::microemu::app::ui::swt::SwtDeviceComponent::SwtDeviceComponent;
use crate::org::microemu::device::swt::PostLoadSwtImmutableImageProcessor::PostLoadSwtImmutableImageProcessor;
use crate::org::microemu::device::swt::PostLoadSwtMutableImageProcessor::PostLoadSwtMutableImageProcessor;
use crate::org::microemu::device::swt::SwtImmutableImage::SwtImmutableImage;
use crate::org::microemu::device::swt::SwtMutableImage::SwtMutableImage;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ImageCopyUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>>,
    pub features: Option<Rc<RefCell<Features>>>,
    pub openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>>,
    pub openGLUtil: Option<Rc<RefCell<OpenGLUtil>>>,
    pub openGLESImageExclusionUtil: Option<Rc<RefCell<OpenGLESImageExclusionUtil>>>,
    pub NO_COPY: String,
    pub UNABLE: String,
    pub INFORMATION: String,
    pub LEADERBOARD: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageCopyUtil
impl crate::java::lang::JavaCycles::JavaTrace for ImageCopyUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.features, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLESImageExclusionUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.features);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLESImageExclusionUtil);
    }
}

pub static ImageCopyUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ImageCopyUtil>>>> = crate::JavaStatic::new(|| ImageCopyUtil::new());

impl ImageCopyUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ImageCopyUtil>>> {
        return ImageCopyUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            gameFeatureFactory: None,
            features: None,
            openGLFeatureFactory: None,
            openGLUtil: None,
            openGLESImageExclusionUtil: None,
            NO_COPY: String::new(),
            UNABLE: String::new(),
            INFORMATION: String::new(),
            LEADERBOARD: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.gameFeatureFactory = GameFeatureFactory::getInstance();
        this.features = Features::getInstance();
        this.openGLFeatureFactory = OpenGLFeatureFactory::getInstance();
        this.openGLUtil = OpenGLUtil::getInstance();
        this.openGLESImageExclusionUtil = OpenGLESImageExclusionUtil::getInstance();
        this.NO_COPY = String::from("SWT should not copy images after initial loading as the alpha is not honored");
        this.UNABLE = String::from("Unable to scale image without dimensions");
        this.INFORMATION = String::from("about_");
        this.LEADERBOARD = String::from("leaderboard");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn createImageForRotation(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        if jcall!(self.features).isFeature(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = originalImage.clone();
            image = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::addImage(self.openGLUtil.clone(), image.clone())).clone(); java_value };
            return image.clone();
        } else {
            return self.createImage(originalImage.clone());
        }
    }
    

    // throws Exception
    pub fn createImage(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return originalImage.clone();
        }
        let mut originalImage2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = originalImage.clone();
        if jcall!(self.features).isFeature(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            if jcall!(originalImage).getType() >= crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage_TYPE.with(Clone::clone) {
                let mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>> = SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getOpenGLESImage(originalImage.clone());
                originalImage2 = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getBitmapImage(openGLESImage.clone())).clone(); java_value };
            }
        }
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = None;
        if jcall!(originalImage2).isMutable() {
            let mut originalMutableImage: Option<Rc<RefCell<SwtMutableImage>>> = (originalImage2).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtMutableImage>() }, "ClassCastException: not a SwtMutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtMutableImage>) } });
            image = { let java_value = (SwtMutableImage::new1_Image(SwtDeviceComponent::createImage_ImageData(jcall!(({ let java_field = jcall!(originalMutableImage).image.clone(); java_field })).getImageData())).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
        } else {
            let mut originalImmutableImage: Option<Rc<RefCell<SwtImmutableImage>>> = (originalImage2).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtImmutableImage>() }, "ClassCastException: not a SwtImmutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtImmutableImage>) } });
            image = { let java_value = (SwtMutableImage::new1_Image(SwtDeviceComponent::createImage_ImageData(jcall!(({ let java_field = jcall!(originalImmutableImage).image.clone(); java_field })).getImageData())).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
        }
        image = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::addImage(self.openGLUtil.clone(), image.clone())).clone(); java_value };
        return image.clone();
    }
    

    // throws Exception
    pub fn createImageWH(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut width: i32, mut height: i32, mut mutable: bool) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut originalImage2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = originalImage.clone();
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return originalImage.clone();
        }
        if jcall!(self.features).isFeature(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            if SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::isCustomScaling(self.openGLESImageExclusionUtil.clone(), originalImage.clone()) {
                return self.createImage2(originalImage.clone(), width.clone(), height.clone(), mutable.clone());
            }
            if jcall!(originalImage).getType() >= crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage_TYPE.with(Clone::clone) {
                let mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>> = SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getOpenGLESImage(originalImage.clone());
                originalImage2 = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getBitmapImage(openGLESImage.clone())).clone(); java_value };
            }
        }
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = None;
        if jcall!(originalImage2).isMutable() && mutable {
            let mut originalMutableImage: Option<Rc<RefCell<SwtMutableImage>>> = (originalImage2).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtMutableImage>() }, "ClassCastException: not a SwtMutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtMutableImage>) } });
            if jcall!(originalMutableImage).getImage().is_some() {
                let mut imageData2: Option<Rc<RefCell<ImageData>>> = jcall!(({ let java_field = jcall!(originalMutableImage).image.clone(); java_field })).getImageData();
                let mut imageData: Option<Rc<RefCell<ImageData>>> = jcall!(imageData2).scaledTo(width.clone(), height.clone());
                image = { let java_value = (SwtMutableImage::new1_Image(SwtDeviceComponent::createImage_ImageData(imageData.clone())).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
            } else {
                image = { let java_value = (SwtMutableImage::new2(jcall!(originalMutableImage).getName(), PostLoadSwtMutableImageProcessor::new(originalMutableImage.clone()).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::PostLoadImageProcessor::PostLoadImageProcessorDyn>>)).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
            }
        } else {
            let mut originalImmutableImage: Option<Rc<RefCell<SwtImmutableImage>>> = (originalImage2).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtImmutableImage>() }, "ClassCastException: not a SwtImmutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtImmutableImage>) } });
            if jcall!(originalImmutableImage).getImage().is_some() {
                let mut imageData2: Option<Rc<RefCell<ImageData>>> = jcall!(({ let java_field = jcall!(originalImmutableImage).image.clone(); java_field })).getImageData();
                if width > 0 && height > 0 {
                    let mut imageData: Option<Rc<RefCell<ImageData>>> = jcall!(imageData2).scaledTo(width.clone(), height.clone());
                    image = { let java_value = (SwtImmutableImage::new2_String_Image(jcall!(originalImage).getName(), SwtDeviceComponent::createImage_ImageData(imageData.clone())).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
                } else {
                    jcall!(self.logUtil).putF(self.UNABLE.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
                    image = { let java_value = (SwtImmutableImage::new2(jcall!(originalImmutableImage).getName(), PostLoadSwtImmutableImageProcessor::new(originalImmutableImage.clone()).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::PostLoadImageProcessor::PostLoadImageProcessorDyn>>)).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
                }
            } else {
                image = { let java_value = (SwtImmutableImage::new2(jcall!(originalImmutableImage).getName(), PostLoadSwtImmutableImageProcessor::new(originalImmutableImage.clone()).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::PostLoadImageProcessor::PostLoadImageProcessorDyn>>)).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
            }
        }
        image = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::addImage(self.openGLUtil.clone(), image.clone())).clone(); java_value };
        return image.clone();
    }
    

    // throws Exception
    pub fn createImage2(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut width: i32, mut height: i32, mut mutable: bool) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut originalImage2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = originalImage.clone();
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return originalImage.clone();
        }
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = None;
        if jcall!(self.features).isFeature(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            let mut displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
            if jcall!(originalImage).getType() >= crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage_TYPE.with(Clone::clone) {
                let mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>> = SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getOpenGLESImage(originalImage.clone());
                let mut openGLESImageProperties: Option<Rc<RefCell<OpenGLESImageProperties>>> = ({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageProperties.clone(); java_field }).clone();
                let mut openGLWidth: i32 = jcall!(({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLBitmap.clone(); java_field })).getWidth();
                let mut openGLHeight: i32 = jcall!(({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLBitmap.clone(); java_field })).getHeight();
                jcall!(openGLESImageProperties).scaleX2 = ((((width) as f32)) / ((openGLWidth) as f32));
                jcall!(openGLESImageProperties).scaleX = (jcall!(openGLESImageProperties).scaleX2).clone();
                jcall!(openGLESImageProperties).scaleY2 = ((((height) as f32)) / ((openGLHeight) as f32));
                jcall!(openGLESImageProperties).scaleY = (jcall!(openGLESImageProperties).scaleY2).clone();
                jcall!(openGLESImageProperties).scaleX = ({ let java_field = jcall!(openGLESImageProperties).scaleX.clone(); java_field }) * 0.75_f32;
                jcall!(openGLESImageProperties).scaleY = ({ let java_field = jcall!(openGLESImageProperties).scaleY.clone(); java_field }) * 0.75_f32;
                if jcall!(originalImage).getHeight() % 2 != 0 {
                    jcall!(openGLESImageProperties).scaleX2 += 1.0_f32 / ((openGLWidth) as f32);
                    jcall!(openGLESImageProperties).scaleY2 += 1.0_f32 / ((openGLHeight) as f32);
                }
                image = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::asImage(openGLESImage.clone())).clone(); java_value };
            } else {
                image = originalImage.clone();
                let mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>> = SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getOpenGLESImage(SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::addImage(self.openGLUtil.clone(), image.clone()));
                let mut openGLESImageProperties: Option<Rc<RefCell<OpenGLESImageProperties>>> = ({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageProperties.clone(); java_field }).clone();
                jcall!(openGLESImageProperties).scaleX2 = ((((width) as f32)) / ((jcall!(openGLESImage).getWidth()) as f32));
                jcall!(openGLESImageProperties).scaleX = (jcall!(openGLESImageProperties).scaleX2).clone();
                jcall!(openGLESImageProperties).scaleY2 = ((((height) as f32)) / ((jcall!(openGLESImage).getHeight()) as f32));
                jcall!(openGLESImageProperties).scaleY = (jcall!(openGLESImageProperties).scaleY2).clone();
                if jcall!(image).getName().starts_with(&self.INFORMATION.clone()) {
                    jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageTranslate = OpenGLESDeviceImageTranslate::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImageTranslate::OpenGLESImageTranslateDyn>>);
                    let mut openGLESDeviceImageTranslate: Option<Rc<RefCell<OpenGLESDeviceImageTranslate>>> = (({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageTranslate.clone(); java_field })).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<OpenGLESDeviceImageTranslate>() }, "ClassCastException: not a OpenGLESDeviceImageTranslate"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<OpenGLESDeviceImageTranslate>) } });
                    jcall!(openGLESDeviceImageTranslate).translateX = ((jcall!(displayInfoSingleton).getLastWidth()) as f32) / 1.4_f32 / ({ let java_field = jcall!(openGLESImageProperties).scaleX.clone(); java_field });
                    jcall!(openGLESDeviceImageTranslate).translateY = ((jcall!(displayInfoSingleton).getLastHeight() / 4) as f32) / ({ let java_field = jcall!(openGLESImageProperties).scaleY.clone(); java_field });
                    jcall!(openGLESImageProperties).scaleX = ({ let java_field = jcall!(openGLESImageProperties).scaleX.clone(); java_field }) * 0.25_f32;
                    jcall!(openGLESImageProperties).scaleY = ({ let java_field = jcall!(openGLESImageProperties).scaleY.clone(); java_field }) * 0.25_f32;
                } else {
                    jcall!(openGLESImageProperties).scaleX = ({ let java_field = jcall!(openGLESImageProperties).scaleX.clone(); java_field }) * 0.75_f32;
                    jcall!(openGLESImageProperties).scaleY = ({ let java_field = jcall!(openGLESImageProperties).scaleY.clone(); java_field }) * 0.75_f32;
                    if jcall!(image).getName().starts_with(&self.LEADERBOARD.clone()) {
                        jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageTranslate = OpenGLESDeviceImageTranslate::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImageTranslate::OpenGLESImageTranslateDyn>>);
                        let mut openGLESDeviceImageTranslate: Option<Rc<RefCell<OpenGLESDeviceImageTranslate>>> = (({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageTranslate.clone(); java_field })).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<OpenGLESDeviceImageTranslate>() }, "ClassCastException: not a OpenGLESDeviceImageTranslate"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<OpenGLESDeviceImageTranslate>) } });
                        jcall!(openGLESDeviceImageTranslate).translateX = ((-jcall!(displayInfoSingleton).getLastWidth() / 40) as f32) / ({ let java_field = jcall!(openGLESImageProperties).scaleX.clone(); java_field });
                    }
                    if jcall!(image).getName().starts_with(&self.LEADERBOARD.clone()) {
                    } else {
                        jcall!(openGLESImageProperties).scaleX = 1.0_f32;
                        jcall!(openGLESImageProperties).scaleY = 1.0_f32;
                    }
                }
                image = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::asImage(openGLESImage.clone())).clone(); java_value };
            }
        } else {
            if jcall!(originalImage2).isMutable() && mutable {
                let mut originalMutableImage: Option<Rc<RefCell<SwtMutableImage>>> = (originalImage2).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtMutableImage>() }, "ClassCastException: not a SwtMutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtMutableImage>) } });
                if jcall!(originalMutableImage).getImage().is_some() {
                    let mut imageData2: Option<Rc<RefCell<ImageData>>> = jcall!(({ let java_field = jcall!(originalMutableImage).image.clone(); java_field })).getImageData();
                    let mut imageData: Option<Rc<RefCell<ImageData>>> = jcall!(imageData2).scaledTo(width.clone(), height.clone());
                    image = { let java_value = (SwtMutableImage::new1_Image(SwtDeviceComponent::createImage_ImageData(imageData.clone())).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
                } else {
                    image = { let java_value = (SwtMutableImage::new2(jcall!(originalMutableImage).getName(), PostLoadSwtMutableImageProcessor::new(originalMutableImage.clone()).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::PostLoadImageProcessor::PostLoadImageProcessorDyn>>)).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
                }
            } else {
                let mut originalImmutableImage: Option<Rc<RefCell<SwtImmutableImage>>> = (originalImage2).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtImmutableImage>() }, "ClassCastException: not a SwtImmutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtImmutableImage>) } });
                if jcall!(originalImmutableImage).getImage().is_some() {
                    let mut imageData2: Option<Rc<RefCell<ImageData>>> = jcall!(({ let java_field = jcall!(originalImmutableImage).image.clone(); java_field })).getImageData();
                    let mut imageData: Option<Rc<RefCell<ImageData>>> = jcall!(imageData2).scaledTo(width.clone(), height.clone());
                    image = { let java_value = (SwtImmutableImage::new2_String_Image(jcall!(originalImage).getName(), SwtDeviceComponent::createImage_ImageData(imageData.clone())).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
                } else {
                    image = { let java_value = (SwtImmutableImage::new2(jcall!(originalImmutableImage).getName(), PostLoadSwtImmutableImageProcessor::new(originalImmutableImage.clone()).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::PostLoadImageProcessor::PostLoadImageProcessorDyn>>)).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>)).clone(); java_value };
                }
            }
            image = { let java_value = (SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::addImage(self.openGLUtil.clone(), image.clone())).clone(); java_value };
        }
        return image.clone();
    }
    

    // throws Exception
    pub fn createImageScale(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut canvasScale: f32, mut resize: bool) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return originalImage.clone();
        }
        let mut newWidth: i32 = (((((jcall!(originalImage).getWidth()) as f32) * canvasScale)) as i32);
        let mut newHeight: i32 = (((((jcall!(originalImage).getHeight()) as f32) * canvasScale)) as i32);
        if resize {
            if newWidth < newHeight {
                newWidth = newHeight.clone();
            }
            if newHeight < newWidth {
                newHeight = newWidth.clone();
            }
        }
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = self.createImageWH(originalImage.clone(), newWidth.clone(), newHeight.clone(), true);
        if jcall!(image).isMutable() {
            let mut originalImageData: Option<Rc<RefCell<ImageData>>> = jcall!(({ let java_object = (jcall!(originalImage).getImage()).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>().expect("ClassCastException").clone()) })).getImageData();
            let mut mutableImage2: Option<Rc<RefCell<SwtMutableImage>>> = (image).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtMutableImage>() }, "ClassCastException: not a SwtMutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtMutableImage>) } });
            let mut halfWidthDelta: i32 = (newWidth - jcall!(originalImage).getWidth()) / 2;
            let mut halfHeightDelta: i32 = (newHeight - jcall!(originalImage).getHeight()) / 2;
            let mut originalPixelArray: Vec<i32> = vec![0; (jcall!(originalImage).getWidth() * jcall!(originalImage).getHeight()) as usize];
            let mut newPixelArray: Vec<i32> = vec![0; (jcall!(image).getWidth() * jcall!(image).getHeight()) as usize];
            let mut width: i32 = jcall!(originalImage).getWidth();
            let mut height: i32 = jcall!(originalImage).getHeight();
            for i in (0..height) {
                jcall!(originalImageData).getPixels_int_int_int_intArray_int(0, i.clone(), width.clone(), originalPixelArray.clone(), (i * width).clone());
            }
            for index in (halfWidthDelta..width) {
                for index2 in (halfHeightDelta..height) {
                    newPixelArray[(index + (index2 * width)) as usize] = { let java_value = (originalPixelArray[((index - halfWidthDelta) + ((index2 - halfHeightDelta) * width)) as usize]).clone(); java_value }.clone();
                }
            }
            jcall!(jcall!(({ let java_object = (jcall!(mutableImage2).getImage()).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>().expect("ClassCastException").clone()) })).getImageData()).setPixels_int_int_int_intArray_int(0, 0, jcall!(image).getWidth(), newPixelArray.clone(), 0);
            return image.clone();
        } else {
            let mut originalImmutableImage: Option<Rc<RefCell<SwtImmutableImage>>> = (image).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtImmutableImage>() }, "ClassCastException: not a SwtImmutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtImmutableImage>) } });
            let mut originalImageData: Option<Rc<RefCell<ImageData>>> = jcall!(({ let java_object = (jcall!(originalImage).getImage()).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>().expect("ClassCastException").clone()) })).getImageData();
            let mut halfWidthDelta: i32 = (newWidth - jcall!(originalImage).getWidth()) / 2;
            let mut halfHeightDelta: i32 = (newHeight - jcall!(originalImage).getHeight()) / 2;
            let mut originalPixelArray: Vec<i32> = vec![0; (jcall!(originalImage).getWidth() * jcall!(originalImage).getHeight()) as usize];
            let mut newPixelArray: Vec<i32> = vec![0; (jcall!(image).getWidth() * jcall!(image).getHeight()) as usize];
            let mut width: i32 = jcall!(originalImage).getWidth();
            let mut height: i32 = jcall!(originalImage).getHeight();
            for i in (0..height) {
                jcall!(originalImageData).getPixels_int_int_int_intArray_int(0, i.clone(), width.clone(), originalPixelArray.clone(), (i * width).clone());
            }
            for index in (halfWidthDelta..width) {
                for index2 in (halfHeightDelta..height) {
                    newPixelArray[(index + (index2 * width)) as usize] = { let java_value = (originalPixelArray[((index - halfWidthDelta) + ((index2 - halfHeightDelta) * width)) as usize]).clone(); java_value }.clone();
                }
            }
            jcall!(jcall!(({ let java_object = (jcall!(originalImmutableImage).getImage()).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>().expect("ClassCastException").clone()) })).getImageData()).setPixels_int_int_int_intArray_int(0, 0, jcall!(image).getWidth(), newPixelArray.clone(), 0);
            return image.clone();
        }
    }
}

