// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.image.sprite
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::game::Sprite::Sprite;
use crate::org::allbinary::game::layer::SpriteFactory::SpriteFactory;
use crate::org::allbinary::graphics::opengles::OpenGLUtil::OpenGLUtil;
use crate::org::allbinary::image::ImageCache::ImageCache;
use crate::org::allbinary::image::ImageCacheFactory::ImageCacheFactory;
use crate::org::allbinary::image::opengles::OpenGLESImageExclusionUtil::OpenGLESImageExclusionUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::J2SEMath::J2SEMath;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::media::image::ImageScaleUtil::ImageScaleUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AnimationFactorySpriteScaleUtil {
    pub imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>,
    pub imageScaleUtil: Option<Rc<RefCell<ImageScaleUtil>>>,
    pub openGLUtil: Option<Rc<RefCell<OpenGLUtil>>>,
    pub j2seMath: Option<Rc<RefCell<J2SEMath>>>,
    pub openGLESImageExclusionUtil: Option<Rc<RefCell<OpenGLESImageExclusionUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AnimationFactorySpriteScaleUtil
impl crate::java::lang::JavaCycles::JavaTrace for AnimationFactorySpriteScaleUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageCache, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageScaleUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.j2seMath, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLESImageExclusionUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageCache);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageScaleUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.j2seMath);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLESImageExclusionUtil);
    }
}

pub static AnimationFactorySpriteScaleUtil_instance: crate::JavaStatic<Option<Rc<RefCell<AnimationFactorySpriteScaleUtil>>>> = crate::JavaStatic::new(|| AnimationFactorySpriteScaleUtil::new());

impl AnimationFactorySpriteScaleUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            imageCache: None,
            imageScaleUtil: None,
            openGLUtil: None,
            j2seMath: None,
            openGLESImageExclusionUtil: None,
        };
        this.imageCache = ImageCacheFactory::getInstance();
        this.imageScaleUtil = ImageScaleUtil::getInstance();
        this.openGLUtil = OpenGLUtil::getInstance();
        this.j2seMath = J2SEMath::getInstance();
        this.openGLESImageExclusionUtil = OpenGLESImageExclusionUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AnimationFactorySpriteScaleUtil>>> {
        return AnimationFactorySpriteScaleUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn createImage(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut width: i32, mut height: i32, mut scaleWidth: i32, mut scaleHeight: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>> {
        let mut spriteFactory: Option<Rc<RefCell<SpriteFactory>>> = SpriteFactory::getInstance();
        let mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>> = None;
        let mut scaledImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = None;
        if scaleWidth != 0 && scaleHeight != 0 {
            let mut scaleX: f32 = (((scaleWidth) as f32)) / (((width) as f32));
            let mut scaleY: f32 = (((scaleHeight) as f32)) / (((height) as f32));
            if (scaleX == 1.0_f32 && scaleY == 1.0_f32) || (scaleX == 0.0_f32 || scaleY == 0.0_f32) {
                scaledImage = { let java_value = (jcall!(self.openGLUtil).addImage(image.clone())).clone(); java_value };
                sprite = { let java_value = (jcall!(spriteFactory).createSprite(scaledImage.clone(), width.clone(), height.clone())).clone(); java_value };
            } else {
                if jcall!(self.openGLESImageExclusionUtil).isCustomScaling(image.clone()) {
                    let mut width2: i32 = jcall!(self.j2seMath).round((((scaleWidth)) as f32) - 0.5_f32);
                    let mut height2: i32 = jcall!(self.j2seMath).round((((scaleHeight)) as f32) - 0.5_f32);
                    let mut multiplesOf16Width: i32 = width2 / 16;
                    let mut by16Width: i32 = multiplesOf16Width * 16;
                    scaleX = (((by16Width) as f32)) / ((width) as f32);
                    let mut multiplesOf16Height: i32 = height2 / 16;
                    let mut by16Height: i32 = multiplesOf16Height * 16;
                    scaleY = (((by16Height) as f32)) / ((height) as f32);
                    if scaleWidth < width {
                        scaleX = scaleX * 2.35_f32;
                    }
                    if scaleHeight < height {
                        scaleY = scaleY * 2.35_f32;
                    }
                }
                scaledImage = { let java_value = (jcall!(self.imageScaleUtil).createImage2(self.imageCache.clone(), image.clone(), scaleX.clone(), 1.0_f32, scaleY.clone(), 1.0_f32, true)).clone(); java_value };
                sprite = { let java_value = (jcall!(spriteFactory).createSprite(scaledImage.clone(), (((((width) as f32) * scaleX)) as i32), (((((height) as f32) * scaleY)) as i32))).clone(); java_value };
            }
        } else {
            scaledImage = { let java_value = (jcall!(self.openGLUtil).addImage(image.clone())).clone(); java_value };
            sprite = { let java_value = (jcall!(spriteFactory).createSprite(scaledImage.clone(), width.clone(), height.clone())).clone(); java_value };
        }
        return sprite.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            imageCache: None,
            imageScaleUtil: None,
            openGLUtil: None,
            j2seMath: None,
            openGLESImageExclusionUtil: None,
        }
    }
}

