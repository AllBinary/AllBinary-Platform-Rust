// Generated Code Do Not Modify
// package org.allbinary.device
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL::GL;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::font::FontDebugBase::FontDebugBase;
use crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::GraphicsInterface::GraphicsInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OpenGLESGraphics {
    pub base: Graphics,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub gl: Option<Rc<RefCell<dyn GL10>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESGraphics
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESGraphics {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gl, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gl);
    }
}

impl OpenGLSurfaceChangedInterface for OpenGLESGraphics {
    fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) { Self::set(self, gl) }
}
impl GraphicsInterface for OpenGLESGraphics {
    fn setFontDebug(&mut self, mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut fontDebug: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::FontDebugBase::FontDebugBaseDyn>>>) { Self::setFontDebug(self, font, fontDebug) }
}

impl OpenGLESGraphics {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: Graphics::new_struct(),
            commonStrings: None,
            gl: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        this.gl = crate::org::allbinary::device::NullGL10::NullGL10_NULL_GL10.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn GL10>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn updateGL(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) {
    }
    

    pub fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) {
    }
    

    // throws Exception
    pub fn init(&mut self) {
    }
    

    // throws Exception
    pub fn update(&mut self) {
    }
    

    pub fn setOrthoginalMode(&mut self) {
    }
    

    pub fn setCameraMode(&mut self) {
    }
    

    pub fn getGl10(&mut self) -> Option<Rc<RefCell<dyn GL10>>> {
        return self.gl.clone();
    }
    

    pub fn setFontDebug(&mut self, mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut fontDebug: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::FontDebugBase::FontDebugBaseDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
}
impl std::ops::Deref for OpenGLESGraphics {
    type Target = Graphics;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLESGraphics {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait OpenGLESGraphicsDyn: crate::javax::microedition::lcdui::Graphics::GraphicsDyn + crate::org::allbinary::device::GraphicsInterface::GraphicsInterface + crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface {
    fn as_OpenGLESGraphics(&self) -> &OpenGLESGraphics;
    fn as_OpenGLESGraphics_mut(&mut self) -> &mut OpenGLESGraphics;
    fn updateGL(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) { OpenGLESGraphics::updateGL(self.as_OpenGLESGraphics_mut(), gl) }
    fn init(&mut self) { OpenGLESGraphics::init(self.as_OpenGLESGraphics_mut()) }
    fn update(&mut self) { OpenGLESGraphics::update(self.as_OpenGLESGraphics_mut()) }
    fn setOrthoginalMode(&mut self) { OpenGLESGraphics::setOrthoginalMode(self.as_OpenGLESGraphics_mut()) }
    fn setCameraMode(&mut self) { OpenGLESGraphics::setCameraMode(self.as_OpenGLESGraphics_mut()) }
    fn getGl10(&mut self) -> Option<Rc<RefCell<dyn GL10>>> { OpenGLESGraphics::getGl10(self.as_OpenGLESGraphics_mut()) }
}
impl OpenGLESGraphicsDyn for OpenGLESGraphics {
    fn as_OpenGLESGraphics(&self) -> &OpenGLESGraphics { self }
    fn as_OpenGLESGraphics_mut(&mut self) -> &mut OpenGLESGraphics { self }
}

impl crate::javax::microedition::lcdui::Graphics::GraphicsDyn for OpenGLESGraphics {
    fn as_Graphics(&self) -> &crate::javax::microedition::lcdui::Graphics::Graphics { &self.base }
    fn as_Graphics_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Graphics::Graphics { &mut self.base }
}


