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
// package org.allbinary.business.category
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::data::tree::dom::DomNodeInterface::DomNodeInterface;
use crate::org::w3c::dom::Document::Document;
use crate::org::w3c::dom::Node::Node;
use crate::java::lang::Exception::*;
use super::CategoryInterface::CategoryInterface;
use super::CategoryView::CategoryView;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct CategoriesView {
    pub categoryInterface: Option<Rc<RefCell<dyn CategoryInterface>>>,
}

impl DomNodeInterface for CategoriesView {
    fn toXmlNode(&mut self, mut document: Option<Rc<RefCell<Document>>>) -> Option<Rc<RefCell<Node>>> { Self::toXmlNode(self, document) }
}

impl CategoriesView {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut categoryInterface: Option<Rc<RefCell<dyn CategoryInterface>>>) -> Self {
        let mut this = Self {
            categoryInterface: None,
        };
        this.categoryInterface = categoryInterface.clone();
        this
    }

    pub fn new(mut categoryInterface: Option<Rc<RefCell<dyn CategoryInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(categoryInterface))))
    }
    

    // throws Exception
    pub fn toXmlNode(&mut self, mut document: Option<Rc<RefCell<Document>>>) -> Option<Rc<RefCell<Node>>> {
        let mut node: Option<Rc<RefCell<Node>>> = jcall!(CategoryView::new(self.categoryInterface.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::category::CategoryView::CategoryViewDyn>>)).toXmlNode(document.clone());
        let mut childArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(jcall!(self.categoryInterface).getChildNodes()).toArray();
        let mut size: i32 = (childArray.len() as i32).clone();
        for i in (0..size) {
            let mut childCategoryInterface: Option<Rc<RefCell<dyn CategoryInterface>>> = { let java_object = (childArray[(i) as usize]).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn CategoryInterface>>>>().expect("ClassCastException").clone()) };
            let mut childCategoryNode: Option<Rc<RefCell<Node>>> = jcall!(CategoriesView::new(childCategoryInterface.clone())).toXmlNode(document.clone());
            jcall!(node).appendChild(childCategoryNode.clone());
        }
        return node.clone();
    }
}

