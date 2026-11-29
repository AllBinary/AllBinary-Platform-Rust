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
// package org.allbinary.logic.visual.transform
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::javax::xml::transform::URIResolver::URIResolver;
use crate::org::allbinary::data::tree::dom::BasicUriResolver::BasicUriResolver;
use crate::org::allbinary::data::tree::dom::CustomUriResolver::CustomUriResolver;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::logic::visual::transform::info::TransformInfoInterface::TransformInfoInterface;
use crate::org::allbinary::logic::visual::transform::info::objectConfig::TransformInfoObjectConfigAndManipulatorFactory::TransformInfoObjectConfigAndManipulatorFactory;
use crate::org::allbinary::logic::visual::transform::info::objectConfig::TransformInfoObjectConfigInterface::TransformInfoObjectConfigInterface;
use crate::java::lang::Exception::*;
use super::BasicTransformer::BasicTransformer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TransformInfoCustomUriTransformer {
    pub base: BasicTransformer,
}

impl crate::org::allbinary::logic::visual::transform::info::CompositeTransformInfoInterface::CompositeTransformInfoInterface for TransformInfoCustomUriTransformer {
    fn getTransformInfoInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::visual::transform::info::TransformInfoInterface::TransformInfoInterface>>> { crate::org::allbinary::logic::visual::transform::AbTransformer::AbTransformer::getTransformInfoInterface(crate::org::allbinary::logic::visual::transform::AbTransformer::AbTransformerDyn::as_AbTransformer_mut(self)) }
}

impl TransformInfoCustomUriTransformer {
    

    pub fn new_struct(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut transformInfoInterface: Option<Rc<RefCell<dyn TransformInfoInterface>>>) -> Self {
        let mut this = Self {
            base: BasicTransformer::new_struct(abeClientInformation.clone(), transformInfoInterface.clone()),
        };
        // super(...) is in the struct literal above
        let mut transformInfoObjectConfigInterface: Option<Rc<RefCell<dyn TransformInfoObjectConfigInterface>>> = (jcall!(TransformInfoObjectConfigAndManipulatorFactory::getInstance()).getInstance2(abeClientInformation.clone(), transformInfoInterface.clone())).clone();
        { let java_arguments = ((CustomUriResolver::new({ let java_argument = jcall!(transformInfoObjectConfigInterface).getImportUriPath(); java_argument }, (this.getURIResolver()).clone())).clone() /* as URIResolver */,); this.setURIResolver(java_arguments.0) };
        this
    }

    pub fn new(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut transformInfoInterface: Option<Rc<RefCell<dyn TransformInfoInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(abeClientInformation, transformInfoInterface))))
    }
}
impl std::ops::Deref for TransformInfoCustomUriTransformer {
    type Target = BasicTransformer;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TransformInfoCustomUriTransformer {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::visual::transform::AbTransformer::AbTransformerDyn for TransformInfoCustomUriTransformer {
    fn as_AbTransformer(&self) -> &crate::org::allbinary::logic::visual::transform::AbTransformer::AbTransformer { &self.base.base }
    fn as_AbTransformer_mut(&mut self) -> &mut crate::org::allbinary::logic::visual::transform::AbTransformer::AbTransformer { &mut self.base.base }
}
impl crate::org::allbinary::logic::visual::transform::BasicTransformer::BasicTransformerDyn for TransformInfoCustomUriTransformer {
    fn as_BasicTransformer(&self) -> &crate::org::allbinary::logic::visual::transform::BasicTransformer::BasicTransformer { &self.base }
    fn as_BasicTransformer_mut(&mut self) -> &mut crate::org::allbinary::logic::visual::transform::BasicTransformer::BasicTransformer { &mut self.base }
}


