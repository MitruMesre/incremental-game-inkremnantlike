use std::collections::HashMap;

use crate::action::ActionDefinition;
use crate::resource::ResourceDefinition;

pub struct GameState {
    resource_counts: HashMap<ResourceDefinition, u32>,
}
impl GameState {
    pub fn new() -> Self {
        GameState {
            resource_counts: HashMap::new(),
        }
    }
    fn is_unlocked_resource(&self, resource: &ResourceDefinition) -> bool {
        self.resource_counts.contains_key(resource)
    }
    /// True if all of its input ingredients are unlocked
    fn is_unlocked_action(&self, action: &ActionDefinition) -> bool {
        action
            .inputs()
            .iter()
            .all(|(resource, _amt)| self.is_unlocked_resource(resource))
    }
    fn is_maxxed(&self, resource: &ResourceDefinition) -> bool {
        let maximum_capacity = match self
            .calculate_maximums()
            .into_iter()
            .find_map(|(r, cap)| if r != *resource { None } else { Some(cap) })
        {
            Some(cap) => cap,
            None => return false, // not unlocked
        };

        self.resource_counts[resource] == maximum_capacity
    }
    fn is_hidden(&self, action: &ActionDefinition) -> bool {
        let action_is_hidden_when_this_resource_is_maxxed = match action.hide_when_maxed() {
            Some(resource) => resource,
            None => return false,
        };
        self.is_maxxed(&action_is_hidden_when_this_resource_is_maxxed)
    }
    fn is_visible(&self, action: &ActionDefinition) -> bool {
        !self.is_hidden(action) && self.is_unlocked_action(action)
    }
    fn sufficient_inputs(&self, action: &ActionDefinition) -> bool {
        action
            .inputs()
            .iter()
            .all(|(resource, amount)| self.resource_counts.get(resource).unwrap_or(&0) >= amount)
    }
    fn all_outputs_capped(&self, action: &ActionDefinition) -> bool {
        action
            .outputs()
            .iter()
            .all(|(resource, _amount)| self.is_maxxed(resource))
    }
    pub fn action_state(&self, action: &ActionDefinition) -> ActionState {
        if self.is_hidden(action) {
            ActionState::Hidden
        } else if !self.sufficient_inputs(action) {
            ActionState::InsufficientInput
        } else if self.all_outputs_capped(action) {
            ActionState::AllOutputsCapped
        } else {
            ActionState::Clickable
        }
    }
    fn is_clickable(&self, action: &ActionDefinition) -> bool {
        self.action_state(action) == ActionState::Clickable
    }
    fn calculate_per_seconds(&self) -> Vec<(ResourceDefinition, u32)> {
        // this does not group things, so ((Herbs, 1), (Herbs, 1)) can exist, instead of (Herbs, 2)
        // this shouldn't matter, since the only consumer (self.tick()) treats both implementations equally
        self.resource_counts
            .iter()
            .flat_map(|(resource, resource_amount)| {
                resource
                    .per_second_grants()
                    .iter()
                    .map(move |(r, amt)| (r.clone(), amt * resource_amount))
            })
            .collect() // consumes iterator, ending borrow, so that self.tick() can modify using it

        // this feels overcomplicated
        // im basically iterating over each resource, and for each one iterating over the per_second_grants
        // and then i have to also multiply the gamestate's resource count of that resource by the per second grants
    }
    fn calculate_maximums(&self) -> Vec<(ResourceDefinition, u32)> {
        // calculate_maximums: resource def stores baseline max,
        // then go through each resource's "max capacity grants",
        // which modify other resources' capacities.

        // TODO: this seems expensive for what it does, especially how it's used in self.is_hidden(action)

        // stolen logic from self.calculate_per_seconds()
        let mut max_counts: HashMap<ResourceDefinition, u32> = self
            .resource_counts
            .keys()
            .map(|resource| (resource.clone(), resource.default_max()))
            .collect();

        let max_count_modifiers = self
            .resource_counts
            .iter()
            .flat_map(|(resource, resource_amount)| {
                resource
                    .max_capacity_grants()
                    .iter()
                    .map(move |(r, amt)| (r.clone(), amt * resource_amount))
            })
            .collect::<Vec<_>>(); // consumes iterator, ending borrow

        // unlike self.calculate_per_seconds(), this has to group by resource
        for (resource, max) in max_count_modifiers {
            max_counts
                .entry(resource)
                .and_modify(|total_max| *total_max += max);
        }

        max_counts.into_iter().collect()
    }
    pub fn click(&mut self, action: &ActionDefinition) {
        if !self.is_clickable(action) {
            return;
        }
        for (input_resource, amount) in action.inputs() {
            self.resource_counts
                .entry(*input_resource)
                .and_modify(|amt| *amt -= amount);
        }
        for (output_resource, amount) in action.outputs() {
            self.resource_counts
                .entry(*output_resource)
                .and_modify(|amt| *amt += amount)
                .or_insert(*amount);
        }
        self.clamp_all_resources();
    }
    fn clamp_all_resources(&mut self) {
        // clamp should be a loop that runs until nothing changes.
        for (resource, cap) in self.calculate_maximums() {
            let current = self.resource_counts[&resource];
            self.resource_counts.insert(resource, current.min(cap));
        }
    }
    pub fn tick(&mut self) {
        // todo: run tick once per second.

        // todo: accumulate time when window is not active,
        // and then run tick multiple times upon refocus.
        // if a tick doesn't change anything, end "catchup".
        for (resource, per_second) in self.calculate_per_seconds() {
            self.resource_counts
                .entry(resource)
                .and_modify(|amt| *amt += per_second);
            self.clamp_all_resources();
        }
    }
    pub fn resources_display(&self) -> Vec<(ResourceDefinition, String)> {
        // todo: check resourcedef.hidden()
        // todo: sort by resourcedef.root (tiebreak in declaration order)
        let mut resources: Vec<_> = self
            .calculate_maximums() // already filters to visible ones
            .into_iter()
            .filter(|(resource, _)| !resource.hidden())
            .map(|(resource, max_amount)| {
                let current_amount = self.resource_counts[&resource];
                let s = format!("{}  {}/{}", resource.name(), current_amount, max_amount);
                (resource, s)
            })
            .collect();
        // temporary sort alphabetically
        resources.sort_unstable_by_key(|(_resource, display)| display.clone());
        resources
    }
    pub fn actions_display(&self) -> Vec<(ActionDefinition, String)> {
        ActionDefinition::ALL
            .iter()
            .filter(|action| self.is_visible(action))
            .map(|action| {
                let s = action.name().to_string();
                (action.clone(), s)
            })
            .collect()
    }
}

#[derive(PartialEq, Eq)]
pub enum ActionState {
    Clickable,
    InsufficientInput,
    AllOutputsCapped,
    Hidden,
}
impl ActionState {
    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            ActionState::Clickable => (46, 160, 100),
            ActionState::InsufficientInput => (190, 65, 65),
            ActionState::AllOutputsCapped => (180, 155, 45),
            ActionState::Hidden => (0, 0, 0), // probably never called
        }
    }
}
