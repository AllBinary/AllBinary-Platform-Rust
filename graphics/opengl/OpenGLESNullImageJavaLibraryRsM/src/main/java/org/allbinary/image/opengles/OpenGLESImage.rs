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
// package org.allbinary.image.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL::GL;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::NullImage::NullImage;
use crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBase;
use crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory;
use crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactory;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface;
use super::OpenGLESImageProperties::OpenGLESImageProperties;
use super::OpenGLESImageProcessor::OpenGLESImageProcessor;
use super::OpenGLESImageTranslate::OpenGLESImageTranslate;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//OpenGLESNullImageJavaLibrary
pub struct OpenGLESImage {
    pub base: Image,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>,
    pub openGLBitmap: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>>,
    pub openGLESImageProperties: Option<Rc<RefCell<OpenGLESImageProperties>>>,
    pub imageProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImageProcessor::OpenGLESImageProcessorDyn>>>,
    pub openGLESImageTranslate: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImageTranslate::OpenGLESImageTranslateDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESImage
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESImage {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.textureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLBitmap, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLESImageProperties, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLESImageTranslate, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.textureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLBitmap);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLESImageProperties);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLESImageTranslate);
    }
}

pub static OpenGLESImage_NULL_OPENGL_IMAGE: crate::JavaStatic<Option<Rc<RefCell<dyn OpenGLESImageDyn>>>> = crate::JavaStatic::new(|| OpenGLESImage::new(crate::javax::microedition::lcdui::NullImage::NullImage_NULL_IMAGE.with(Clone::clone).clone(), crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory_NULL_PLATFORM_BITMAP_BASE_FACTORY.with(Clone::clone).clone(), crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactory_NULL_PLATFORM_TEXTURE_BASE_FACTORY.with(Clone::clone).clone()).map(|reference| reference as Rc<RefCell<dyn OpenGLESImageDyn>>));
pub static OpenGLESImage_texture2dList: crate::JavaStatic<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>> = crate::JavaStatic::new(|| BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
pub static OpenGLESImage_TYPE: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 4);
impl OpenGLSurfaceChangedInterface for OpenGLESImage {
    fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) { Self::set(self, gl) }
}

impl OpenGLESImage {
    

    pub fn new_struct(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut bitmapFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn>>>, mut textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>) -> Self {
        let mut this = Self {
            base: Image::new_struct(),
            commonStrings: None,
            textureFactory: None,
            openGLBitmap: None,
            openGLESImageProperties: None,
            imageProcessor: None,
            openGLESImageTranslate: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        this.openGLESImageProperties = OpenGLESImageProperties::new();
        this.imageProcessor = OpenGLESImageProcessor::getInstance();
        this.openGLESImageTranslate = OpenGLESImageTranslate::getInstance();
        this.openGLBitmap = { let java_value = (jcall!(bitmapFactory).createBitmap(image.clone())).clone(); java_value };
        this.textureFactory = textureFactory.clone();
        this
    }

    pub fn new(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut bitmapFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn>>>, mut textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(image, bitmapFactory, textureFactory)))))
    }
    

    // throws Exception
    pub fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    pub fn initTexture(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) -> bool {
        return false;
    }
    

    pub fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) {
    }
    

    pub fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) {
    }
    

    pub fn getType(&mut self) -> i32 {
        return OpenGLESImage_TYPE.with(Clone::clone).clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " OpenGLESImage Image ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Image::ImageDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " OpenGLESImage Image ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Image::ImageDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Image::default_struct(),
            commonStrings: None,
            textureFactory: None,
            openGLBitmap: None,
            openGLESImageProperties: None,
            imageProcessor: None,
            openGLESImageTranslate: None,
        }
    }
}
impl std::ops::Deref for OpenGLESImage {
    type Target = Image;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLESImage {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait OpenGLESImageDyn: crate::javax::microedition::lcdui::Image::ImageDyn + crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface {
    fn as_OpenGLESImage(&self) -> &OpenGLESImage;
    fn as_OpenGLESImage_mut(&mut self) -> &mut OpenGLESImage;
    fn initTexture(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) -> bool { OpenGLESImage::initTexture(self.as_OpenGLESImage_mut(), gl) }
    fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) { OpenGLESImage::drawRegion(self.as_OpenGLESImage_mut(), gl, viewHeight, x_src, y_src, width, height, x, y, z) }
    fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) { OpenGLESImage::draw(self.as_OpenGLESImage_mut(), gl, x, y, z) }
}
impl OpenGLESImageDyn for OpenGLESImage {
    fn as_OpenGLESImage(&self) -> &OpenGLESImage { self }
    fn as_OpenGLESImage_mut(&mut self) -> &mut OpenGLESImage { self }
}

impl crate::javax::microedition::lcdui::Image::ImageDyn for OpenGLESImage {
    fn as_Image(&self) -> &crate::javax::microedition::lcdui::Image::Image { &self.base }
    fn as_Image_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Image::Image { &mut self.base }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}


