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
use crate::java::io::InputStream::InputStream;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::NullImage::NullImage;
use crate::org::allbinary::device::NullGL10::NullGL10;
use crate::org::allbinary::graphics::opengles::renderer::AllBinaryRendererBase3::AllBinaryRendererBase3;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::image::ImageCache::ImageCache;
use crate::org::allbinary::image::ImageCacheFactory::ImageCacheFactory;
use crate::org::allbinary::image::PreResourceImageUtil::PreResourceImageUtil;
use crate::org::allbinary::thread::SynchObject::SynchObject;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::OpenGLESImage::OpenGLESImage;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//ImageCacheOpenGLESJavaLibrary
pub struct OpenGLImageCache {
    pub base: ImageCache,
    pub imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>,
    pub preResourceImageUtil: Option<Rc<RefCell<PreResourceImageUtil>>>,
    pub gl: Option<Rc<RefCell<dyn GL10>>>,
    pub lock: Option<Rc<RefCell<SynchObject>>>,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub renderer: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::renderer::AllBinaryRendererBase3::AllBinaryRendererBase3Dyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLImageCache
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLImageCache {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageCache, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.preResourceImageUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gl, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.lock, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.renderer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageCache);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.preResourceImageUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gl);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.lock);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.renderer);
    }
}


impl OpenGLImageCache {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: ImageCache::new_struct(),
            imageCache: None,
            preResourceImageUtil: None,
            gl: None,
            lock: None,
            list: None,
            renderer: None,
        };
        this.imageCache = ImageCacheFactory::getInstance();
        this.preResourceImageUtil = PreResourceImageUtil::getInstance();
        this.gl = crate::org::allbinary::device::NullGL10::NullGL10_NULL_GL10.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn GL10>>);
        this.lock = SynchObject::new();
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.renderer = AllBinaryRendererBase3::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::renderer::AllBinaryRendererBase3::AllBinaryRendererBase3Dyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn addListener(&mut self, mut renderer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        self.renderer = { let java_object = (renderer).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::renderer::AllBinaryRendererBase3::AllBinaryRendererBase3Dyn>>>>().expect("ClassCastException").clone()) };
    }
    

    // throws Exception
    pub fn update(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) {
        self.gl = gl.clone();
        { // synchronized (self.lock)
            for index in (0..={ let java_bound = jcall!(self.list).size() - 1; java_bound }).rev() {
                let mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>> = ({ let java_object = (jcall!(self.list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>>>().expect("ClassCastException").clone()) });
                if !match (&openGLESImage, &crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage_NULL_OPENGL_IMAGE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    jcall!(openGLESImage).as_OpenGLESImage_mut().set(gl.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>));
                }
            }
        }
    }
    

    // throws Exception
    pub fn createImage(&mut self, mut caller: String, mut width: i32, mut height: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut textureSize: i32 = width.clone();
        if height > width {
            textureSize = height.clone();
        }
        while (textureSize % 4) != 0 {
            textureSize += 1;
        }
        width = textureSize.clone();
        height = textureSize.clone();
        let mut image2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.imageCache).get(caller.clone(), width.clone(), height.clone());
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.preResourceImageUtil).encapsulate(image2.clone());
        { // synchronized (self.lock)
            if !match (&image, &crate::javax::microedition::lcdui::NullImage::NullImage_NULL_IMAGE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.list).add(crate::java_into_object(image.clone()));
            }
        }
        return image.clone();
    }
    

    // throws Exception
    pub fn createImageFromInputStream(&mut self, mut key: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut cachedImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.imageCache).getWithKey(crate::java_into_object(key.clone()));
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(self.preResourceImageUtil).encapsulate(cachedImage.clone());
        { // synchronized (self.lock)
            if !match (&image, &crate::javax::microedition::lcdui::NullImage::NullImage_NULL_IMAGE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.list).add(crate::java_into_object(image.clone()));
            }
        }
        return image.clone();
    }
    

    pub fn getGlP(&mut self) -> Option<Rc<RefCell<dyn GL10>>> {
        return self.gl.clone();
    }
    

    pub fn init(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { // synchronized (self.lock)
                if jcall!(self.list).contains(crate::java_into_object(image.clone())) {
                    panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
                }
                jcall!(self.list).add(crate::java_into_object(image.clone()));
            }
            jcall!(self.renderer).add(image.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
}
impl std::ops::Deref for OpenGLImageCache {
    type Target = ImageCache;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLImageCache {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::image::ImageCache::ImageCacheDyn for OpenGLImageCache {
    fn as_ImageCache(&self) -> &crate::org::allbinary::image::ImageCache::ImageCache { &self.base }
    fn as_ImageCache_mut(&mut self) -> &mut crate::org::allbinary::image::ImageCache::ImageCache { &mut self.base }
    fn addListener(&mut self, mut renderer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { Self::addListener(self, renderer) }
}
impl crate::org::allbinary::image::ImageCacheBase::ImageCacheBaseDyn for OpenGLImageCache {
    fn as_ImageCacheBase(&self) -> &crate::org::allbinary::image::ImageCacheBase::ImageCacheBase { &self.base.base }
    fn as_ImageCacheBase_mut(&mut self) -> &mut crate::org::allbinary::image::ImageCacheBase::ImageCacheBase { &mut self.base.base }
    fn get(&mut self, p1: String, p2: i32, p3: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> { crate::org::allbinary::image::ImageCache::ImageCache::get(crate::org::allbinary::image::ImageCache::ImageCacheDyn::as_ImageCache_mut(self), p1, p2, p3) }
    fn getWithKey(&mut self, p1: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> { crate::org::allbinary::image::ImageCache::ImageCache::getWithKey(crate::org::allbinary::image::ImageCache::ImageCacheDyn::as_ImageCache_mut(self), p1) }
    fn createImage(&mut self, mut caller: String, mut width: i32, mut height: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> { Self::createImage(self, caller, width, height) }
    fn createImageFromInputStream(&mut self, mut key: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> { Self::createImageFromInputStream(self, key, inputStream) }
    fn init(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) { Self::init(self, image) }
}


