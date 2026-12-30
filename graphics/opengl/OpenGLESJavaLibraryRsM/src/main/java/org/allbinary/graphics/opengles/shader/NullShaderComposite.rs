// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
// package org.allbinary.graphics.opengles.shader
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::org::allbinary::graphics::opengles::NullOpenGLProcessorFactory::NullOpenGLProcessorFactory;
use crate::org::allbinary::graphics::opengles::OpenGLCapabilities::OpenGLCapabilities;
use crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessor;
use super::ShaderComposite::ShaderComposite;
use super::Shader::Shader;
use super::CompositeShaderUpdater::CompositeShaderUpdater;
use super::ShaderInitializer::ShaderInitializer;
use super::ModelViewProjection::ModelViewProjection;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct NullShaderComposite {
    pub base: ShaderComposite,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullShaderComposite
impl crate::java::lang::JavaCycles::JavaTrace for NullShaderComposite {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static NullShaderComposite_instance: crate::JavaStatic<Option<Rc<RefCell<NullShaderComposite>>>> = crate::JavaStatic::new(|| NullShaderCompositeAnonymous1::new().map(|reference| Rc::new(RefCell::new(Rc::try_unwrap(reference).ok().expect("new object is not shared").into_inner().base))));

impl NullShaderComposite {
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderCompositeDyn>>> {
        return NullShaderComposite_instance.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderCompositeDyn>>);
    }
    

    pub fn new_struct(mut requiresOpenGLVersion: String, mut shaderArray: Vec<Option<Rc<RefCell<Shader>>>>, mut compositeShaderUpdater: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::CompositeShaderUpdater::CompositeShaderUpdaterDyn>>>, mut shaderInitializer: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderInitializer::ShaderInitializerDyn>>>, mut modelViewProjection: Option<Rc<RefCell<ModelViewProjection>>>, mut colorOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut vertexOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut disableProgramShaderOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>) -> Self {
        let mut this = Self {
            base: ShaderComposite::new_struct(requiresOpenGLVersion.clone(), shaderArray.clone(), compositeShaderUpdater.clone(), shaderInitializer.clone(), modelViewProjection.clone(), colorOpenGLProcessor.clone(), vertexOpenGLProcessor.clone(), disableProgramShaderOpenGLProcessor.clone()),
        };
        // super(...) is in the struct literal above
        this.useProgramShaderOpenGLProcessor = { let java_value = (NullOpenGLProcessorFactory::getInstance()).clone(); java_value };
        this
    }

    pub fn new(mut requiresOpenGLVersion: String, mut shaderArray: Vec<Option<Rc<RefCell<Shader>>>>, mut compositeShaderUpdater: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::CompositeShaderUpdater::CompositeShaderUpdaterDyn>>>, mut shaderInitializer: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderInitializer::ShaderInitializerDyn>>>, mut modelViewProjection: Option<Rc<RefCell<ModelViewProjection>>>, mut colorOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut vertexOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut disableProgramShaderOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(requiresOpenGLVersion, shaderArray, compositeShaderUpdater, shaderInitializer, modelViewProjection, colorOpenGLProcessor, vertexOpenGLProcessor, disableProgramShaderOpenGLProcessor))))
    }
}
impl std::ops::Deref for NullShaderComposite {
    type Target = ShaderComposite;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NullShaderComposite {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderCompositeDyn for NullShaderComposite {
    fn as_ShaderComposite(&self) -> &crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderComposite { &self.base }
    fn as_ShaderComposite_mut(&mut self) -> &mut crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderComposite { &mut self.base }
}


pub struct NullShaderCompositeAnonymous1 {
    pub base: NullShaderComposite,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullShaderCompositeAnonymous1
impl crate::java::lang::JavaCycles::JavaTrace for NullShaderCompositeAnonymous1 {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl NullShaderCompositeAnonymous1 {
        

        pub fn new_struct() -> Self {
            let mut this = Self {
            base: NullShaderComposite::new_struct(({ let java_field = jcall!(OpenGLCapabilities::getInstance()).VERSION_2_0.clone(); java_field }).clone(), vec![Shader::new(), Shader::new()], CompositeShaderUpdater::getInstance(), ShaderInitializer::getInstance(), ModelViewProjection::getInstance(), NullOpenGLProcessorFactory::getInstance(), NullOpenGLProcessorFactory::getInstance(), NullOpenGLProcessorFactory::getInstance()),
            };
            // super(...) is in the struct literal above
            this
        }

        pub fn new() -> Option<Rc<RefCell<Self>>> {
            Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
        }
        

        pub fn init(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) {
        }
}
impl std::ops::Deref for NullShaderCompositeAnonymous1 {
    type Target = NullShaderComposite;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NullShaderCompositeAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderCompositeDyn for NullShaderCompositeAnonymous1 {
    fn as_ShaderComposite(&self) -> &crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderComposite { &self.base.base }
    fn as_ShaderComposite_mut(&mut self) -> &mut crate::org::allbinary::graphics::opengles::shader::ShaderComposite::ShaderComposite { &mut self.base.base }
    fn init(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) { Self::init(self, gl) }
}


