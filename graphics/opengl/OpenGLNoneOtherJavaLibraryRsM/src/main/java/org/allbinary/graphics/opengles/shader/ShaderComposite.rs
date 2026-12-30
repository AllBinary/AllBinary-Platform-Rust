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
use crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessor;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use super::Shader::Shader;
use super::ShaderInitializer::ShaderInitializer;
use super::CompositeShaderUpdater::CompositeShaderUpdater;
use super::ModelViewProjection::ModelViewProjection;
use super::OpenGLObject3dProcessor::OpenGLObject3dProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ShaderComposite {
    pub disableProgramShaderOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub requiresOpenGLVersion: String,
    pub shaderArray: Vec<Option<Rc<RefCell<Shader>>>>,
    pub shaderInitializer: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderInitializer::ShaderInitializerDyn>>>,
    pub compositeShaderUpdater: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::CompositeShaderUpdater::CompositeShaderUpdaterDyn>>>,
    pub modelViewProjection: Option<Rc<RefCell<ModelViewProjection>>>,
    pub colorOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub vertexOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub useProgramShaderOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub shaderMatrixOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub colorEnableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub normalEnableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub vertexEnableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub textureEnableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub colorDisableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub normalDisableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub vertexDisableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub textureDisableVertexAttribArrayOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub uniformLightPositionOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::OpenGLObject3dProcessor::OpenGLObject3dProcessorDyn>>>,
    pub uniformLightColorOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::OpenGLObject3dProcessor::OpenGLObject3dProcessorDyn>>>,
    pub uniformCameraPositionOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::OpenGLObject3dProcessor::OpenGLObject3dProcessorDyn>>>,
    pub uniformTextureUnitOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::OpenGLObject3dProcessor::OpenGLObject3dProcessorDyn>>>,
    pub programHandle: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ShaderComposite
impl crate::java::lang::JavaCycles::JavaTrace for ShaderComposite {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.disableProgramShaderOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.shaderArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.shaderInitializer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.compositeShaderUpdater, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.modelViewProjection, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.colorOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vertexOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.useProgramShaderOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.shaderMatrixOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.colorEnableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.normalEnableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vertexEnableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.textureEnableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.colorDisableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.normalDisableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vertexDisableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.textureDisableVertexAttribArrayOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.uniformLightPositionOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.uniformLightColorOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.uniformCameraPositionOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.uniformTextureUnitOpenGLProcessor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.disableProgramShaderOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.shaderArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.shaderInitializer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.compositeShaderUpdater);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.modelViewProjection);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.colorOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vertexOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.useProgramShaderOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.shaderMatrixOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.colorEnableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.normalEnableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vertexEnableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.textureEnableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.colorDisableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.normalDisableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vertexDisableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.textureDisableVertexAttribArrayOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.uniformLightPositionOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.uniformLightColorOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.uniformCameraPositionOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.uniformTextureUnitOpenGLProcessor);
    }
}


impl ShaderComposite {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut requiresOpenGLVersion: String, mut shaderArray: Vec<Option<Rc<RefCell<Shader>>>>, mut compositeShaderUpdater: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::CompositeShaderUpdater::CompositeShaderUpdaterDyn>>>, mut shaderInitializer: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderInitializer::ShaderInitializerDyn>>>, mut modelViewProjection: Option<Rc<RefCell<ModelViewProjection>>>, mut colorOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut vertexOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut disableProgramShaderOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>) -> Self {
        let mut this = Self {
            disableProgramShaderOpenGLProcessor: None,
            requiresOpenGLVersion: String::new(),
            shaderArray: Vec::new(),
            shaderInitializer: None,
            compositeShaderUpdater: None,
            modelViewProjection: None,
            colorOpenGLProcessor: None,
            vertexOpenGLProcessor: None,
            useProgramShaderOpenGLProcessor: None,
            shaderMatrixOpenGLProcessor: None,
            colorEnableVertexAttribArrayOpenGLProcessor: None,
            normalEnableVertexAttribArrayOpenGLProcessor: None,
            vertexEnableVertexAttribArrayOpenGLProcessor: None,
            textureEnableVertexAttribArrayOpenGLProcessor: None,
            colorDisableVertexAttribArrayOpenGLProcessor: None,
            normalDisableVertexAttribArrayOpenGLProcessor: None,
            vertexDisableVertexAttribArrayOpenGLProcessor: None,
            textureDisableVertexAttribArrayOpenGLProcessor: None,
            uniformLightPositionOpenGLProcessor: None,
            uniformLightColorOpenGLProcessor: None,
            uniformCameraPositionOpenGLProcessor: None,
            uniformTextureUnitOpenGLProcessor: None,
            programHandle: 0,
        };
        this.useProgramShaderOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.shaderMatrixOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.colorEnableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.normalEnableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.vertexEnableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.textureEnableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.colorDisableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.normalDisableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.vertexDisableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.textureDisableVertexAttribArrayOpenGLProcessor = NullOpenGLProcessorFactory::getInstance();
        this.uniformLightPositionOpenGLProcessor = NullOpenGLTextureProcessor::NullOpenGLTextureProcessor::getInstance();
        this.uniformLightColorOpenGLProcessor = NullOpenGLTextureProcessor::NullOpenGLTextureProcessor::getInstance();
        this.uniformCameraPositionOpenGLProcessor = NullOpenGLTextureProcessor::NullOpenGLTextureProcessor::getInstance();
        this.uniformTextureUnitOpenGLProcessor = NullOpenGLTextureProcessor::NullOpenGLTextureProcessor::getInstance();
        this.requiresOpenGLVersion = requiresOpenGLVersion.clone();
        this.shaderArray = shaderArray.clone();
        this.shaderInitializer = shaderInitializer.clone();
        this.compositeShaderUpdater = compositeShaderUpdater.clone();
        this.modelViewProjection = modelViewProjection.clone();
        this.colorOpenGLProcessor = colorOpenGLProcessor.clone();
        this.vertexOpenGLProcessor = vertexOpenGLProcessor.clone();
        this.disableProgramShaderOpenGLProcessor = disableProgramShaderOpenGLProcessor.clone();
        this
    }

    pub fn new(mut requiresOpenGLVersion: String, mut shaderArray: Vec<Option<Rc<RefCell<Shader>>>>, mut compositeShaderUpdater: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::CompositeShaderUpdater::CompositeShaderUpdaterDyn>>>, mut shaderInitializer: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::shader::ShaderInitializer::ShaderInitializerDyn>>>, mut modelViewProjection: Option<Rc<RefCell<ModelViewProjection>>>, mut colorOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut vertexOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>, mut disableProgramShaderOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(requiresOpenGLVersion, shaderArray, compositeShaderUpdater, shaderInitializer, modelViewProjection, colorOpenGLProcessor, vertexOpenGLProcessor, disableProgramShaderOpenGLProcessor))))
    }
    

    pub fn init(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) {
        self.programHandle = { let java_value = ({ let java_receiver = self.shaderInitializer.clone(); let java_arguments = (gl.clone(), self.shaderArray.clone(), jcall!(StringUtil::getInstance()).getArrayInstance(),); let java_result = jcall!(java_receiver).init(java_arguments.0, java_arguments.1, java_arguments.2); java_result }).clone(); java_value };
    }
}
pub trait ShaderCompositeDyn: std::any::Any {
    fn as_ShaderComposite(&self) -> &ShaderComposite;
    fn as_ShaderComposite_mut(&mut self) -> &mut ShaderComposite;
    fn init(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) { ShaderComposite::init(self.as_ShaderComposite_mut(), gl) }
}
impl ShaderCompositeDyn for ShaderComposite {
    fn as_ShaderComposite(&self) -> &ShaderComposite { self }
    fn as_ShaderComposite_mut(&mut self) -> &mut ShaderComposite { self }
}


