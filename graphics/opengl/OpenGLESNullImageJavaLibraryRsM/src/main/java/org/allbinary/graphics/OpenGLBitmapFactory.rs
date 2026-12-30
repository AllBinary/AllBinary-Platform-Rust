// Generated Code Do Not Modify
// package org.allbinary.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::IOException::IOException;
use crate::java::io::InputStream::InputStream;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBase;
use crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory;
use super::OpenGLBitmapConfig::OpenGLBitmapConfig;
use super::OpenGLBitmap::OpenGLBitmap;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OpenGLBitmapFactory {
    pub base: PlatformBitmapBaseFactory,
    pub ARGB_8888: Option<Rc<RefCell<OpenGLBitmapConfig>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLBitmapFactory
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLBitmapFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ARGB_8888, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ARGB_8888);
    }
}

pub static OpenGLBitmapFactory_instance: crate::JavaStatic<Option<Rc<RefCell<OpenGLBitmapFactory>>>> = crate::JavaStatic::new(|| OpenGLBitmapFactory::new());

impl OpenGLBitmapFactory {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: PlatformBitmapBaseFactory::new_struct(),
            ARGB_8888: None,
        };
        this.ARGB_8888 = OpenGLBitmapConfig::new(crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone()));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<OpenGLBitmapFactory>>> {
        return OpenGLBitmapFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn createBitmap3(&mut self, mut width: i32, mut height: i32, mut config: Option<Rc<RefCell<OpenGLBitmapConfig>>>) -> Option<Rc<RefCell<OpenGLBitmap>>> {
        return OpenGLBitmap::new(crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone()));
    }
    

    // throws IOException
    pub fn decodeStream(&mut self, mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>) -> Option<Rc<RefCell<OpenGLBitmap>>> {
        return OpenGLBitmap::new(crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone()));
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn createBitmap(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>> {
        return OpenGLBitmap::new(crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone())).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>);
    }
}
impl std::ops::Deref for OpenGLBitmapFactory {
    type Target = PlatformBitmapBaseFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLBitmapFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn for OpenGLBitmapFactory {
    fn as_PlatformBitmapBaseFactory(&self) -> &crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory { &self.base }
    fn as_PlatformBitmapBaseFactory_mut(&mut self) -> &mut crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory { &mut self.base }
    fn createBitmap(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>> { Self::createBitmap(self, image) }
}


