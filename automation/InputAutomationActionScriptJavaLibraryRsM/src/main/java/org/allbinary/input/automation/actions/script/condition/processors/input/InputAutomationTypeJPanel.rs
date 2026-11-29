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
// package org.allbinary.input.automation.actions.script.condition.processors.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::javax::swing::DefaultComboBoxModel::DefaultComboBoxModel;
// use crate::javax::swing::GroupLayout::GroupLayout;
// use crate::javax::swing::JComboBox::JComboBox;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JPanel::JPanel;
// use crate::javax::swing::LayoutStyle::LayoutStyle;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct InputAutomationTypeJPanel {
    pub base: JPanel,
    pub inputAutomationTypeJComboBox: Option<Rc<RefCell<JComboBox>>>,
    pub jLabel1: Option<Rc<RefCell<JLabel>>>,
}


impl InputAutomationTypeJPanel {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            inputAutomationTypeJComboBox: None,
            jLabel1: None,
        };
        this.initComponents();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInputAutomationTypeJComboBox(&mut self) -> Option<Rc<RefCell<JComboBox>>> {
        return self.inputAutomationTypeJComboBox.clone();
    }
    

    pub fn setInputAutomationTypeJComboBox(&mut self, mut inputAutomationTypeJComboBox: Option<Rc<RefCell<JComboBox>>>) {
        self.inputAutomationTypeJComboBox = inputAutomationTypeJComboBox.clone();
    }
    

    pub fn initComponents(&mut self) {
        self.inputAutomationTypeJComboBox = JComboBox::new();
        self.jLabel1 = JLabel::new();
        jcall!(self.inputAutomationTypeJComboBox).setModel(DefaultComboBoxModel::new(vec![String::from("DirectX"), String::from("DirectX 8"), String::from("Low Level"), String::from("Java Robot")]));
        jcall!(self.jLabel1).setText(String::from("Input Type:"));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(None /* Java this: a &mut self method has no Rc of itself */);
        self.setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addComponent(self.jLabel1.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.inputAutomationTypeJComboBox.clone(), 0, 98, i16::MAX.clone())));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jLabel1.clone())).addComponent(self.inputAutomationTypeJComboBox.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())));
    }
}
impl std::ops::Deref for InputAutomationTypeJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for InputAutomationTypeJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



