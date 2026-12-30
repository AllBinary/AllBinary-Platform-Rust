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
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureFactory::GameFeatureFactory;
use crate::org::allbinary::graphics::Anchor::Anchor;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::ImageCreationUtil::ImageCreationUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageCopyUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageCreationUtil: Option<Rc<RefCell<ImageCreationUtil>>>,
    pub anchor: i32,
    pub gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>>,
    pub features: Option<Rc<RefCell<Features>>>,
    pub NO_COPY: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageCopyUtil
impl crate::java::lang::JavaCycles::JavaTrace for ImageCopyUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageCreationUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.features, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageCreationUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.features);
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
            imageCreationUtil: None,
            anchor: 0,
            gameFeatureFactory: None,
            features: None,
            NO_COPY: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.imageCreationUtil = ImageCreationUtil::getInstance();
        this.anchor = unsafe { crate::org::allbinary::graphics::Anchor::Anchor_TOP_LEFT.clone() }.clone();
        this.gameFeatureFactory = GameFeatureFactory::getInstance();
        this.features = Features::getInstance();
        this.NO_COPY = String::from("J2ME does not need to copy images after initial loading");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn createImageForRotation(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        return self.createImage(originalImage.clone());
    }
    

    // throws Exception
    pub fn createImage(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).put(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(format!("{}: {:?}", "Exception", ())));
            return originalImage.clone();
        }
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = { let java_receiver = self.imageCreationUtil.clone(); let java_arguments = (jcall!(originalImage).getWidth(), jcall!(originalImage).getHeight(),); let java_result = jcall!(java_receiver).createImageWH(java_arguments.0, java_arguments.1); java_result };
        if jcall!(image).isMutable() {
            jcall!(jcall!(image).getGraphics()).drawImage(originalImage.clone(), 0, 0, self.anchor.clone());
            return image.clone();
        } else {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Not Mutable"))));
        }
    }
    

    // throws Exception
    pub fn createImageScale(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut canvasScale: f32, mut resize: bool) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).put(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(format!("{}: {:?}", "Exception", ())));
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
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.imageCreationUtil).createImageWH(newWidth.clone(), newHeight.clone());
        if jcall!(image).isMutable() {
            let mut halfWidthDelta: i32 = (newWidth - jcall!(originalImage).getWidth()) / 2;
            let mut halfHeightDelta: i32 = (newHeight - jcall!(originalImage).getHeight()) / 2;
            let mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>> = jcall!(image).getGraphics();
            jcall!(graphics).drawImage(originalImage.clone(), halfWidthDelta.clone(), halfHeightDelta.clone(), self.anchor.clone());
            return image.clone();
        } else {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Not Mutable"))));
        }
    }
}

