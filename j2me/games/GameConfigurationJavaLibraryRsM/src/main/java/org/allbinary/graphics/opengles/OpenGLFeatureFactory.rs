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
// package org.allbinary.graphics.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::OpenGLFeature::OpenGLFeature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OpenGLFeatureFactory {
    pub OPENGL_OPTIONS: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_SURFACE_VIEW: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_2D: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_3D: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_2D_AND_3D: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_AUTO_SELECT: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_MINIMUM: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_AS_GAME_THREAD: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS: Option<Rc<RefCell<OpenGLFeature>>>,
    pub IMAGE_COLOR_DEPTH_4444: Option<Rc<RefCell<OpenGLFeature>>>,
    pub IMAGE_COLOR_DEPTH_8888: Option<Rc<RefCell<OpenGLFeature>>>,
    pub IMAGE_COLOR_DEPTH_565: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_COLOR_DEPTH_4444: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_COLOR_DEPTH_8888: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_COLOR_DEPTH_565: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_DRAW_TEXTURE: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_VERTEX_BUFFER_OBJECT: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_SIMPLE_OBJECT3D_PROCESSOR: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_COMPLEX_OBJECT3D_PROCESSOR: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_SIMPLE_TEXTURE_PROCESSOR: Option<Rc<RefCell<OpenGLFeature>>>,
    pub OPENGL_COMPLEX_TEXTURE_PROCESSOR: Option<Rc<RefCell<OpenGLFeature>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLFeatureFactory
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLFeatureFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_OPTIONS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_SURFACE_VIEW, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_2D, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_3D, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_2D_AND_3D, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_AUTO_SELECT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_MINIMUM, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_AS_GAME_THREAD, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IMAGE_COLOR_DEPTH_4444, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IMAGE_COLOR_DEPTH_8888, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IMAGE_COLOR_DEPTH_565, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_COLOR_DEPTH_4444, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_COLOR_DEPTH_8888, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_COLOR_DEPTH_565, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_DRAW_TEXTURE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_VERTEX_BUFFER_OBJECT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_SIMPLE_OBJECT3D_PROCESSOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_COMPLEX_OBJECT3D_PROCESSOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_SIMPLE_TEXTURE_PROCESSOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OPENGL_COMPLEX_TEXTURE_PROCESSOR, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_OPTIONS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_SURFACE_VIEW);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_2D);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_3D);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_2D_AND_3D);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_AUTO_SELECT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_MINIMUM);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_AS_GAME_THREAD);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IMAGE_COLOR_DEPTH_4444);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IMAGE_COLOR_DEPTH_8888);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IMAGE_COLOR_DEPTH_565);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_COLOR_DEPTH_4444);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_COLOR_DEPTH_8888);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_COLOR_DEPTH_565);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_DRAW_TEXTURE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_VERTEX_BUFFER_OBJECT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_SIMPLE_OBJECT3D_PROCESSOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_COMPLEX_OBJECT3D_PROCESSOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_SIMPLE_TEXTURE_PROCESSOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OPENGL_COMPLEX_TEXTURE_PROCESSOR);
    }
}

pub static OpenGLFeatureFactory_instance: crate::JavaStatic<Option<Rc<RefCell<OpenGLFeatureFactory>>>> = crate::JavaStatic::new(|| OpenGLFeatureFactory::new());

impl OpenGLFeatureFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<OpenGLFeatureFactory>>> {
        return OpenGLFeatureFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            OPENGL_OPTIONS: None,
            OPENGL: None,
            OPENGL_SURFACE_VIEW: None,
            OPENGL_2D: None,
            OPENGL_3D: None,
            OPENGL_2D_AND_3D: None,
            OPENGL_AUTO_SELECT: None,
            OPENGL_MINIMUM: None,
            OPENGL_AS_GAME_THREAD: None,
            OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS: None,
            IMAGE_COLOR_DEPTH_4444: None,
            IMAGE_COLOR_DEPTH_8888: None,
            IMAGE_COLOR_DEPTH_565: None,
            OPENGL_COLOR_DEPTH_4444: None,
            OPENGL_COLOR_DEPTH_8888: None,
            OPENGL_COLOR_DEPTH_565: None,
            OPENGL_DRAW_TEXTURE: None,
            OPENGL_VERTEX_BUFFER_OBJECT: None,
            OPENGL_SIMPLE_OBJECT3D_PROCESSOR: None,
            OPENGL_COMPLEX_OBJECT3D_PROCESSOR: None,
            OPENGL_SIMPLE_TEXTURE_PROCESSOR: None,
            OPENGL_COMPLEX_TEXTURE_PROCESSOR: None,
        };
        this.OPENGL_OPTIONS = OpenGLFeature::new(String::from("OpenGL Options"));
        this.OPENGL = OpenGLFeature::new(String::from("OpenGL"));
        this.OPENGL_SURFACE_VIEW = OpenGLFeature::new(String::from("GLSurfaceView"));
        this.OPENGL_2D = OpenGLFeature::new(String::from("OpenGL 2D"));
        this.OPENGL_3D = OpenGLFeature::new(String::from("OpenGL 3D"));
        this.OPENGL_2D_AND_3D = OpenGLFeature::new(String::from("OpenGL 2D/3D"));
        this.OPENGL_AUTO_SELECT = OpenGLFeature::new(String::from("Auto Select"));
        this.OPENGL_MINIMUM = OpenGLFeature::new(String::from("Minimum"));
        this.OPENGL_AS_GAME_THREAD = OpenGLFeature::new(String::from("As game thread"));
        this.OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS = OpenGLFeature::new(String::from("As different threads"));
        this.IMAGE_COLOR_DEPTH_4444 = OpenGLFeature::new(String::from("4444"));
        this.IMAGE_COLOR_DEPTH_8888 = OpenGLFeature::new(String::from("8888"));
        this.IMAGE_COLOR_DEPTH_565 = OpenGLFeature::new(String::from("565"));
        this.OPENGL_COLOR_DEPTH_4444 = OpenGLFeature::new(String::from("4444"));
        this.OPENGL_COLOR_DEPTH_8888 = OpenGLFeature::new(String::from("8888"));
        this.OPENGL_COLOR_DEPTH_565 = OpenGLFeature::new(String::from("565"));
        this.OPENGL_DRAW_TEXTURE = OpenGLFeature::new(String::from("GL_OES_draw_texture"));
        this.OPENGL_VERTEX_BUFFER_OBJECT = OpenGLFeature::new(String::from("vertex_buffer_object"));
        this.OPENGL_SIMPLE_OBJECT3D_PROCESSOR = OpenGLFeature::new(String::from("Simple Object3d Processor"));
        this.OPENGL_COMPLEX_OBJECT3D_PROCESSOR = OpenGLFeature::new(String::from("Complex Object3d Processor"));
        this.OPENGL_SIMPLE_TEXTURE_PROCESSOR = OpenGLFeature::new(String::from("Simple Texture Processor"));
        this.OPENGL_COMPLEX_TEXTURE_PROCESSOR = OpenGLFeature::new(String::from("Complex Texture Processor"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

