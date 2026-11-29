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
// package org.allbinary.data.generator
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::globals::PATH_GLOBALS::PATH_GLOBALS;
use crate::org::allbinary::globals::URLGLOBALS::URLGLOBALS;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::java::lang::Exception::*;
use super::UniqueIdGenerator::UniqueIdGenerator;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct PaymentGatewayIdGenerator {
    pub base: UniqueIdGenerator,
    pub IDFILE: String,
}


impl PaymentGatewayIdGenerator {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: UniqueIdGenerator::new_struct(),
            IDFILE: String::new(),
        };
        this.IDFILE = String::from("paymentgatewayId");
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(URLGLOBALS::getMainPath());
        jcall!(stringBuffer).append(({ let java_field = jcall!(PATH_GLOBALS::getInstance()).INIT_PATH.clone(); java_field }).clone());
        jcall!(stringBuffer).append(this.IDFILE.clone());
        jcall!(stringBuffer).append(crate::org::allbinary::data::generator::UniqueIdGenerator::UniqueIdGenerator_EXT.with(Clone::clone).clone());
        { let java_arguments = (jcall!(stringBuffer).toString(), this.IDFILE.clone(),); this.base.setFile(java_arguments.0, java_arguments.1) };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
}
impl std::ops::Deref for PaymentGatewayIdGenerator {
    type Target = UniqueIdGenerator;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PaymentGatewayIdGenerator {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::data::generator::UniqueIdGenerator::UniqueIdGeneratorDyn for PaymentGatewayIdGenerator {
    fn as_UniqueIdGenerator(&self) -> &crate::org::allbinary::data::generator::UniqueIdGenerator::UniqueIdGenerator { &self.base }
    fn as_UniqueIdGenerator_mut(&mut self) -> &mut crate::org::allbinary::data::generator::UniqueIdGenerator::UniqueIdGenerator { &mut self.base }
}
impl crate::org::allbinary::data::generator::IdGeneratorInterface::IdGeneratorInterface for PaymentGatewayIdGenerator {
    fn getNext(&mut self) -> String { crate::org::allbinary::data::generator::UniqueIdGenerator::UniqueIdGenerator::getNext(crate::org::allbinary::data::generator::UniqueIdGenerator::UniqueIdGeneratorDyn::as_UniqueIdGenerator_mut(self)) }
}


