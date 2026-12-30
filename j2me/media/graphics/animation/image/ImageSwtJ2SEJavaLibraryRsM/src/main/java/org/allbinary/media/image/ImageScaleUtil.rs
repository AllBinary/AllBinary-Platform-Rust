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
use crate::org::allbinary::image::ImageCache::ImageCache;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::ImageCopyUtil::ImageCopyUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ImageScaleUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageCopyUtil: Option<Rc<RefCell<ImageCopyUtil>>>,
    pub gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>>,
    pub features: Option<Rc<RefCell<Features>>>,
    pub NO_COPY: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageScaleUtil
impl crate::java::lang::JavaCycles::JavaTrace for ImageScaleUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageCopyUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.features, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageCopyUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.features);
    }
}

pub static ImageScaleUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ImageScaleUtil>>>> = crate::JavaStatic::new(|| ImageScaleUtil::new());

impl ImageScaleUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ImageScaleUtil>>> {
        return ImageScaleUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            imageCopyUtil: None,
            gameFeatureFactory: None,
            features: None,
            NO_COPY: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.imageCopyUtil = ImageCopyUtil::getInstance();
        this.gameFeatureFactory = GameFeatureFactory::getInstance();
        this.features = Features::getInstance();
        this.NO_COPY = String::from("SWT should not copy images after initial loading as the alpha is not honored");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    // throws Exception
    pub fn createImage2(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut scaleNominatorX: f32, mut scaleDenominatorX: f32, mut scaleNominatorY: f32, mut scaleDenominatorY: f32, mut cached: bool) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        return self.createImage3(imageCache.clone(), originalImage.clone(), scaleNominatorX.clone(), scaleDenominatorX.clone(), scaleNominatorY.clone(), scaleDenominatorY.clone(), cached.clone(), true);
    }
    

    // throws Exception
    pub fn createImage3(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut scaleNominatorX: f32, mut scaleDenominatorX: f32, mut scaleNominatorY: f32, mut scaleDenominatorY: f32, mut cached: bool, mut mutable: bool) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return originalImage.clone();
        }
        let mut width: i32 = { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getWidth(jcall!(originalImage)) };
        let mut height: i32 = { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getHeight(jcall!(originalImage)) };
        let mut scaleX: f32 = scaleNominatorX / scaleDenominatorX;
        let mut scaleY: f32 = scaleNominatorY / scaleDenominatorY;
        let mut scaledImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.imageCopyUtil).createImageWH(originalImage.clone(), (((scaleX * ((width) as f32))) as i32), (((scaleY * ((height) as f32))) as i32), mutable.clone());
        return scaledImage.clone();
    }
    

    // throws Exception
    pub fn scale2(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut originalImageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut ximageToShowArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut unused: i32, mut scaleX: f32, mut scaleY: f32, mut maxScaleX: f32, mut maxScaleY: f32) {
        self.scale(originalImage.clone(), originalImageArray.clone(), ximageToShowArray.clone(), unused.clone(), scaleX.clone(), scaleY.clone(), maxScaleX.clone(), maxScaleY.clone(), true);
    }
    

    // throws Exception
    pub fn scale(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut originalImageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut ximageToShowArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut unused: i32, mut scaleX: f32, mut scaleY: f32, mut maxScaleX: f32, mut maxScaleY: f32, mut mutable: bool) {
        let mut width: i32 = { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getWidth(jcall!(originalImage)) };
        let mut height: i32 = { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getHeight(jcall!(originalImage)) };
        let mut scaledImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.imageCopyUtil).createImageWH(originalImage.clone(), (((scaleX * ((width) as f32))) as i32), (((scaleY * ((height) as f32))) as i32), mutable.clone());
        originalImageArray[(0) as usize] = scaledImage.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ImageScaleUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            imageCopyUtil: None,
            gameFeatureFactory: None,
            features: None,
            NO_COPY: String::new(),
        }
    }
}

