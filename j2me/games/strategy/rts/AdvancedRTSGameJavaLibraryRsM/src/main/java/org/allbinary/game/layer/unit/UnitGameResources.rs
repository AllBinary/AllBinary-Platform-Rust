// 
// AllBinary Open License Version 1 
// Copyright (c) 2006 AllBinary 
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
// package org.allbinary.game.layer.unit
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources;
use crate::org::allbinary::game::layer::resources::GameGraphicsResourceUtil::GameGraphicsResourceUtil;
use crate::org::allbinary::AndroidUtil::AndroidUtil;
use crate::org::allbinary::game::configuration::feature::GraphicsFeatureFactory::GraphicsFeatureFactory;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct UnitGameResources {
    pub base: BasicGameResources,
    pub NAME: String,
    pub RESOURCE_ICON_ANIMATION: String,
    pub RESOURCE_ICON_BUILD: String,
    pub RESOURCE_ICON: String,
    pub ICON_SIZE: String,
}

pub static UnitGameResources_ICON: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("_icon"));
pub static UnitGameResources_BUILD: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("_build"));
pub static UnitGameResources_DESTROY: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("_destroy"));
pub static UnitGameResources_ICON_BUILD: crate::JavaStatic<String> = crate::JavaStatic::new(|| format!("{}{}", String::from("_icon"), UnitGameResources_BUILD.with(Clone::clone)));

impl UnitGameResources {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BasicGameResources::new_struct(),
            NAME: String::new(),
            RESOURCE_ICON_ANIMATION: String::new(),
            RESOURCE_ICON_BUILD: String::new(),
            RESOURCE_ICON: String::new(),
            ICON_SIZE: String::new(),
        };
        this.NAME = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.RESOURCE_ICON_ANIMATION = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.RESOURCE_ICON_BUILD = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.RESOURCE_ICON = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.ICON_SIZE = String::from("_64_by_64.png");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn append(&mut self, mut ROOT: String, mut sizeString: String) {
        { let java_arguments = (ROOT.clone(), sizeString.clone(),); self.base.append(java_arguments.0, java_arguments.1) };
        let mut string: String = jcall!(GameGraphicsResourceUtil::getInstance()).getName();
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).delete(0, jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).length());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(ROOT.clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(UnitGameResources_DESTROY.with(Clone::clone).clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(string.clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(sizeString.clone());
        self.RESOURCE_DESTROY = { let java_value = (jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).toString()).clone(); java_value };
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).delete(0, jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).length());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(UnitGameResources_ICON.with(Clone::clone).clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(ROOT.clone());
        self.RESOURCE_ICON_ANIMATION = { let java_value = (jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).toString()).clone(); java_value };
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).delete(0, jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).length());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(ROOT.clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(UnitGameResources_ICON.with(Clone::clone).clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(string.clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(self.ICON_SIZE.clone());
        self.RESOURCE_ICON = { let java_value = (jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).toString()).clone(); java_value };
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).delete(0, jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).length());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(ROOT.clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(UnitGameResources_ICON_BUILD.with(Clone::clone).clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(string.clone());
        jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).append(self.ICON_SIZE.clone());
        self.RESOURCE_ICON_BUILD = { let java_value = (jcall!(crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources_stringBuffer.with(Clone::clone)).toString()).clone(); java_value };
    }
    

    // throws Exception
    pub fn getString(&mut self) -> String {
        if AndroidUtil::isAndroid() {
            return jcall!(GameGraphicsResourceUtil::getInstance()).getStringForFeature(({ let java_field = jcall!(GraphicsFeatureFactory::getInstance()).SPRITE_QUARTER_ROTATION_GRAPHICS.clone(); java_field }).clone());
        } else {
            return self.base.getString();
        }
    }
}
impl std::ops::Deref for UnitGameResources {
    type Target = BasicGameResources;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for UnitGameResources {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn for UnitGameResources {
    fn as_BasicGameResources(&self) -> &crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources { &self.base }
    fn as_BasicGameResources_mut(&mut self) -> &mut crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResources { &mut self.base }
    fn append(&mut self, mut ROOT: String, mut sizeString: String) { Self::append(self, ROOT, sizeString) }
    fn getString(&mut self) -> String { Self::getString(self) }
}


