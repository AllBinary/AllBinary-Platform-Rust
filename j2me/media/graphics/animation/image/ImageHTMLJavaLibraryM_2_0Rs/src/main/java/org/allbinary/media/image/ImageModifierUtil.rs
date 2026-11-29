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
// package org.allbinary.media.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::graphics::Anchor::Anchor;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::microemu::device::playn::PlaynImage::PlaynImage;
use crate::org::microemu::device::ResourceCallbackStrings::ResourceCallbackStrings;
use crate::playn::core::Callback::Callback;
use crate::playn::core::Canvas::Canvas;
use crate::playn::core::CoreImage::CoreImage;
use crate::playn::core::ImageImpl::ImageImpl;
use crate::playn::html::HTMLPlaynUtil::HTMLPlaynUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageModifierUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub resourceCallbackStrings: Option<Rc<RefCell<ResourceCallbackStrings>>>,
    pub playnUtil: Option<Rc<RefCell<HTMLPlaynUtil>>>,
    pub alphaArray: Vec<bool>,
}


impl ImageModifierUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            resourceCallbackStrings: None,
            playnUtil: None,
            alphaArray: Vec::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.resourceCallbackStrings = ResourceCallbackStrings::getInstance();
        this.playnUtil = HTMLPlaynUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstanceOrCreate() -> Option<Rc<RefCell<ImageModifierUtil>>> {
        return ImageModifierUtil::new();
    }
    

    pub fn setColor(&mut self, mut unusedOriginalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut imageIndex: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
    }
    

    pub fn changeColor(&mut self, mut unusedOriginalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut imageIndex: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
    }
    

    pub fn setAlpha(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut imageIndex: i32, mut alpha: i32) {
        let mut alphaF: f32 = ((alpha) as f32).clone();
        let mut alphaFloat: f32 = alphaF / 255.0_f32;
        self.setAlphaF(originalImage.clone(), image.clone(), imageIndex.clone(), alphaFloat.clone());
    }
    

    pub fn setAlphaF(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut imageIndex: i32, mut alpha: f32) {
        if self.alphaArray[(imageIndex) as usize] {
            { let java_index = (imageIndex) as usize; self.alphaArray[java_index] = false; };
            self.setAlpha2(originalImage.clone(), image.clone(), imageIndex.clone(), alpha.clone());
        }
    }
    

    pub fn setAlpha2(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut imageIndex: i32, mut alpha: f32) {
        let mut htmlImage: Option<Rc<RefCell<PlaynImage>>> = (image).clone() /* as PlaynImage */;
        let mut canvasImage: Option<Rc<RefCell<ImageImpl>>> = (jcall!(htmlImage).getImage()).clone() /* as ImageImpl */;
        let mut originalPlaynImage: Option<Rc<RefCell<CoreImage>>> = (jcall!(((originalImage).clone() /* as PlaynImage */)).getImage()).clone() /* as CoreImage */;
        let mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>> = jcall!(self.playnUtil).getCanvas(canvasImage.clone());
        jcall!(canvas).as_Canvas_mut().clear();
        jcall!(canvas).as_Canvas_mut().setAlpha(alpha.clone());
        jcall!(canvas).as_Canvas_mut().draw(originalPlaynImage.clone(), 0, 0);
    }
    

    pub fn setAlpha3(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut alpha: f32) {
        let mut alphaF: f32 = alpha.clone();
        let mut alphaFloat: f32 = alphaF / 255.0_f32;
        let mut htmlImage: Option<Rc<RefCell<PlaynImage>>> = (image).clone() /* as PlaynImage */;
        let mut canvasImage: Option<Rc<RefCell<ImageImpl>>> = (jcall!(htmlImage).getImage()).clone() /* as ImageImpl */;
        let mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>> = jcall!(self.playnUtil).getCanvas(canvasImage.clone());
        jcall!(canvas).as_Canvas_mut().setAlpha(alphaFloat.clone());
    }
    

    pub fn getImageArray(&mut self, mut originalImageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>) -> Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>> {
        let mut size: i32 = (originalImageArray.len() as i32).clone();
        self.alphaArray = vec![false; (size) as usize];
        let mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>> = vec![None; (size) as usize];
        for index in (0..size) {
            imageArray[(index) as usize] = { let java_value = (originalImageArray[(index) as usize]).clone(); java_value }.clone();
            self.handleImage(imageArray.clone(), index.clone(), originalImageArray[(index) as usize].clone());
        }
        return imageArray.clone();
    }
    

    pub fn handleImage(&mut self, mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut index: i32, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) {
        let mut image3: Option<Rc<RefCell<CoreImage>>> = (jcall!(((image).clone() /* as PlaynImage */)).getImage()).clone() /* as CoreImage */;
        if image3.is_some() {
            if jcall!(image3).isReady() || jcall!(image3).width() + jcall!(image3).height() <= 0 || jcall!(image).getName() == ({ let java_field = jcall!(self.resourceCallbackStrings).FROM_DATA.clone(); java_field }) {
                self.copy(imageArray.clone(), index.clone(), image.clone(), image3.clone());
            } else {
                let mut callback: Option<Rc<RefCell<Callback>>> = ImageCopyCallback::new(self as *const Self as *mut Self, None, None /* Java this: a &mut self method has no Rc of itself */, imageArray.clone(), index.clone(), image.clone(), image3.clone());
                jcall!(image3).addCallback(callback.clone());
            }
        } else {
            { let java_receiver = self.logUtil.clone(); let java_arguments = (({ let java_field = jcall!(self.resourceCallbackStrings).NULL.clone(); java_field }) + jcall!(image).isMutable(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.resourceCallbackStrings).HANDLE_IMAGE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
    }
    

    pub fn copy(&mut self, mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut index: i32, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image3: Option<Rc<RefCell<CoreImage>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut image2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = Image::createImageWH(((jcall!(image3).width()) as i32), ((jcall!(image3).height()) as i32));
            let mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>> = jcall!(image2).getGraphics();
            jcall!(graphics).drawImage(image.clone(), 0, 0, unsafe { crate::org::allbinary::graphics::Anchor::Anchor_TOP_LEFT.clone() }.clone());
            imageArray[(index) as usize] = image2.clone();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).putF(format!("{}{}", ({ let java_field = jcall!(self.commonStrings).EXCEPTION_LABEL.clone(); java_field }), ({ let java_field = jcall!(self.resourceCallbackStrings).DONE.clone(); java_field })), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.resourceCallbackStrings).HANDLE_IMAGE.clone(); java_field }).clone());
            }
        }
    }
    

    pub fn reset(&mut self) {
        let mut size: i32 = (self.alphaArray.len() as i32).clone();
        for index in (0..size) {
            { let java_index = (index) as usize; self.alphaArray[java_index] = true; };
        }
    }
}

pub struct ImageCopyCallback {
    pub imageModifierUtil: Option<Rc<RefCell<ImageModifierUtil>>>,
    pub imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>,
    pub index: i32,
    pub image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>,
    pub image3: Option<Rc<RefCell<CoreImage>>>,
    pub jouter: *mut ImageModifierUtil,
    pub jouter_rc: Option<Rc<RefCell<ImageModifierUtil>>>,
}

// impl Callback for ImageCopyCallback with the methods of the trait

impl ImageCopyCallback {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
        

        pub fn new_struct(jouter: *mut ImageModifierUtil, jouter_rc: Option<Rc<RefCell<ImageModifierUtil>>>, mut imageModifierUtil: Option<Rc<RefCell<ImageModifierUtil>>>, mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut index: i32, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image3: Option<Rc<RefCell<CoreImage>>>) -> Self {
            let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            imageModifierUtil: None,
            imageArray: Vec::new(),
            index: 0,
            image: None,
            image3: None,
            };
            this.imageModifierUtil = imageModifierUtil.clone();
            this.imageArray = imageArray.clone();
            this.index = index.clone();
            this.image = image.clone();
            this.image3 = image3.clone();
            this
        }

        pub fn new(jouter: *mut ImageModifierUtil, jouter_rc: Option<Rc<RefCell<ImageModifierUtil>>>, mut imageModifierUtil: Option<Rc<RefCell<ImageModifierUtil>>>, mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut index: i32, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image3: Option<Rc<RefCell<CoreImage>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), imageModifierUtil, imageArray, index, image, image3))))
        }
        

        pub fn onSuccess(&mut self, mut resource: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut resourceCallbackStrings: Option<Rc<RefCell<ResourceCallbackStrings>>> = ({ let java_field = jcall!(self.imageModifierUtil).resourceCallbackStrings.clone(); java_field }).clone();
            jcall!(logUtil).putF(format!("{}{}", ({ let java_field = jcall!(resourceCallbackStrings).DONE.clone(); java_field }), jcall!(self.image).getName()), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(resourceCallbackStrings).HANDLE_IMAGE.clone(); java_field }).clone());
            jcall!(self.imageModifierUtil).copy(self.imageArray.clone(), self.index.clone(), self.image.clone(), self.image3.clone());
        }
        

        pub fn onFailure(&mut self, mut e: String) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut resourceCallbackStrings: Option<Rc<RefCell<ResourceCallbackStrings>>> = ({ let java_field = jcall!(self.imageModifierUtil).resourceCallbackStrings.clone(); java_field }).clone();
            jcall!(logUtil).put(jcall!(StringMaker::new()).append(({ let java_field = jcall!(({ let java_field = jcall!(self.imageModifierUtil).commonStrings.clone(); java_field })).EXCEPTION_LABEL.clone(); java_field }).clone()).append(({ let java_field = jcall!(resourceCallbackStrings).ERROR.clone(); java_field }).clone()).append(jcall!(self.image).getName()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(resourceCallbackStrings).HANDLE_IMAGE.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
        }
}

