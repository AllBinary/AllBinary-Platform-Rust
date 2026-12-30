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
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureFactory::GameFeatureFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::eclipse::swt::SWT::SWT;
use crate::org::eclipse::swt::graphics::GC::GC;
use crate::org::eclipse::swt::graphics::ImageData::ImageData;
use crate::org::eclipse::swt::graphics::Image::Image;
use super::ImageUtil::ImageUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ImageSwtRotationUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageUtil: Option<Rc<RefCell<ImageUtil>>>,
    pub gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>>,
    pub features: Option<Rc<RefCell<Features>>>,
    pub NO_COPY: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageSwtRotationUtil
impl crate::java::lang::JavaCycles::JavaTrace for ImageSwtRotationUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.features, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.features);
    }
}

pub static ImageSwtRotationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ImageSwtRotationUtil>>>> = crate::JavaStatic::new(|| ImageSwtRotationUtil::new());

impl ImageSwtRotationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ImageSwtRotationUtil>>> {
        return ImageSwtRotationUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            imageUtil: None,
            gameFeatureFactory: None,
            features: None,
            NO_COPY: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.imageUtil = ImageUtil::getInstance();
        this.gameFeatureFactory = GameFeatureFactory::getInstance();
        this.features = Features::getInstance();
        this.NO_COPY = String::from("SWT should not copy images after initial loading as the alpha is not honored");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getRotatedImage(&mut self, mut bufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut totalAngle: i32) -> Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return bufferedImage.clone();
        }
        return bufferedImage.clone();
    }
    

    pub fn getRotatedImage2(&mut self, mut bufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut newBufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut gc: Option<Rc<RefCell<GC>>>, mut angle: f32) -> Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> {
        if !jcall!(self.features).isFeature(({ let java_field = jcall!(self.gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone()) {
            jcall!(self.logUtil).putF(self.NO_COPY.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            return bufferedImage.clone();
        }
        return bufferedImage.clone();
    }
    

    pub fn rotateImage(&mut self, mut originalSwtImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut newSwtImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut gc: Option<Rc<RefCell<GC>>>, mut totalAngle: i32) -> Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> {
        return self.getRotatedImage2(originalSwtImage.clone(), newSwtImage.clone(), gc.clone(), ((totalAngle) as f32).clone());
    }
    

    pub fn getRotatedImageSWT(&mut self, mut bufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut newSwtImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut gc: Option<Rc<RefCell<GC>>>, mut totalAngle: i32) -> Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> {
        return self.getRotatedImage2(bufferedImage.clone(), newSwtImage.clone(), gc.clone(), ((totalAngle) as f32).clone());
    }
    

    pub fn getRotatedImages(&mut self, mut bufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>, mut numberOfFrames: i32, mut totalAngle: i32) -> Vec<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>> {
        let mut bufferedImageArray: Vec<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>> = vec![None; (numberOfFrames) as usize];
        let mut angle: i32 = 0;
        let mut size: i32 = (bufferedImageArray.len() as i32).clone();
        for index in (0..size) {
            angle = (totalAngle / size) * index;
            bufferedImageArray[(index) as usize] = self.getRotatedImage(bufferedImage.clone(), angle.clone());
        }
        return bufferedImageArray.clone();
    }
    

    pub fn createSpriteImage(&mut self, mut bufferedImageArray: Vec<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>) -> Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> {
        let mut columns: i32 = 9;
        let mut rows: i32 = 0;
        let mut size: i32 = (bufferedImageArray.len() as i32).clone();
        if size < columns {
            columns = size.clone();
        }
        rows = (size / columns);
        if size % columns != 0 {
            rows += 1;
        }
        let mut firstBufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> = bufferedImageArray[(0) as usize].clone();
        let mut imageData: Option<Rc<RefCell<ImageData>>> = jcall!(firstBufferedImage).getImageData();
        let mut bufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> = jcall!(self.imageUtil).create(({ let java_field = jcall!(imageData).width.clone(); java_field }) * columns, ({ let java_field = jcall!(imageData).height.clone(); java_field }) * rows);
        let mut gc: Option<Rc<RefCell<GC>>> = GC::new1(bufferedImage.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Drawable::Drawable>>));
        jcall!(gc).setAntialias(crate::org::eclipse::swt::SWT::SWT_ON.with(Clone::clone).clone());
        jcall!(gc).setInterpolation(crate::org::eclipse::swt::SWT::SWT_HIGH.with(Clone::clone).clone());
        let mut columnIndex: i32 = 0;
        let mut rowIndex: i32 = 0;
        let mut nextBufferedImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> = None;
        for index in (0..size) {
            if index / 9 != 0 && index % 9 == 0 {
                rowIndex += 1;
                columnIndex = 0;
            }
            nextBufferedImage = { let java_value = (bufferedImageArray[(index) as usize]).clone(); java_value }.clone();
            imageData = { let java_value = (jcall!(nextBufferedImage).getImageData()).clone(); java_value };
            jcall!(gc).drawImage9(bufferedImage.clone(), 0, 0, ({ let java_field = jcall!(jcall!(bufferedImage).getBounds()).width.clone(); java_field }).clone(), ({ let java_field = jcall!(jcall!(bufferedImage).getBounds()).height.clone(); java_field }).clone(), ({ let java_field = jcall!(imageData).width.clone(); java_field }) * columnIndex, ({ let java_field = jcall!(imageData).height.clone(); java_field }) * rowIndex, ({ let java_field = jcall!(imageData).width.clone(); java_field }).clone(), ({ let java_field = jcall!(imageData).height.clone(); java_field }).clone());
            columnIndex += 1;
        }
        jcall!(gc).dispose();
        return bufferedImage.clone();
    }
}

